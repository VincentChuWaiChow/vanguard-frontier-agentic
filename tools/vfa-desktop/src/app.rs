//! Native shell: a context bar with the explicit checkout picker, a surface
//! sidebar and the loaded context. Owner direction (design/product-context.md):
//! Kit defaults with Kit's theme primary as the one accent, compact density,
//! plain factual text, top context bar and left sidebar.
//!
//! The engine's `SourceSession` owns identity, validation and the operation
//! guard. Loading runs on GPUI's background executor, never on the UI thread,
//! and only one load runs at a time, so the session never ends up holding a
//! context other than the one the operator asked for last.

use std::ops::Range;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui_kit::base::Button as BaseButton;
use gpui_kit::component::IndexPath;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::select::{SearchableVec, Select, SelectEvent, SelectState};
use gpui_kit::component::theme::ActiveTheme as _;
use gpui_kit::component::{Disableable as _, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext as _, Context, Entity, FocusHandle, FontWeight,
    Hsla, InteractiveElement as _, IntoElement, KeyDownEvent, ParentElement as _,
    PathPromptOptions, Render, Role, ScrollHandle, ScrollStrategy, SharedString,
    StatefulInteractiveElement as _, Styled as _, Subscription, Task, TestSupportExt as _,
    UniformListScrollHandle, Window, WindowOptions, div, img, point, px, rems, uniform_list,
};
use vfa_engine::engine::catalog::EntityId;
use vfa_engine::engine::contracts::{ShutdownChoice, SourceWatchState, SourceWatchStatus};
use vfa_engine::engine::runtime::EngineClient;
use vfa_engine::engine::session::{ContextTag, OperationId, SessionError, SourceSession};
use vfa_engine::engine::snapshot::CatalogSnapshot;
use vfa_engine::persistence::operations::OperationStatus;

use crate::assets::BRAND_MARK;
use crate::catalog::details::{details, inert};
use crate::catalog::filters::{Filters, Options, no_match};
use crate::catalog::search::{self, Outcome, Refreshed, Reload, SharedEngine};
use crate::catalog::{CatalogBrowser, Collection, freshness, status as collection_status};
use crate::checkout_picker::{
    DataStatus, PickerState, context_status, failure_text, is_nonterminal,
};
use crate::engine_bridge;
use crate::in_view::InView;
use crate::jobs::{Jobs, JobsEvent};

const LOCKED_TEXT: &str = "Source changes are locked until every running operation finishes.";
const BUSY_LOADING: &str = "A checkout is still loading. Wait for it to finish, then choose again.";
const BUSY_REFRESHING: &str = "The checkout is refreshing. Wait for it to finish, then try again.";
/// Why automatic refresh is off once the host's source feed has ended.
const WATCH_ENDED: &str = "the engine stopped watching the checkout";

type Choices = SelectState<SearchableVec<String>>;

/// The operator asked to close the window while a validation step runs
/// (R9.7). The window stays until the step has ended and its record is saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// Asked, and no choice made yet.
    Asked,
    /// Close once the step has ended by itself.
    Waiting,
    /// The step was asked to cancel; close once it has ended.
    Cancelling,
    /// The engine was asked to stop; close once it has. This cannot be taken
    /// back.
    Stopping,
}

/// After this time the window says that the engine host has not stopped. It
/// stays all the same: without it the Desktop would go on unseen and keep the
/// profile, or on macOS end and leave the step running.
const STOP_LIMIT: Duration = Duration::from_secs(10);
/// How long a quit that cannot be refused waits for the running step's end.
const QUIT_LIMIT: Duration = Duration::from_secs(5);

/// How often a window that waits for a record asks the engine to save it.
const RETRY_PAUSE: Duration = Duration::from_secs(2);

/// What the main area shows. The context bar and the checkout stay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Catalog,
    Validation,
}

impl Surface {
    pub const ALL: [Self; 2] = [Self::Catalog, Self::Validation];

    pub fn name(self) -> &'static str {
        match self {
            Self::Catalog => "Catalog",
            Self::Validation => "Validation",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Self::Catalog => "nav-catalog",
            Self::Validation => "nav-validation",
        }
    }
}

// Layout sizes (R13.6). Sizes beside text are in rems, so they follow the
// theme's text size; at Kit's default 16 px rem each equals the pixel size
// it replaced, so the default layout keeps its look.
/// The surface sidebar's width, in pixels.
const NAV_WIDTH: f32 = 168.;
/// `context-main`'s horizontal padding (`p_3`) on both sides, in rems.
const MAIN_PADDING_X: f32 = 1.5;
/// The search field's width: 220 px at 16 px.
const SEARCH_WIDTH: f32 = 13.75;
/// Each filter select's width: 200 px at 16 px.
const SELECT_WIDTH: f32 = 12.5;
/// The list column beside the details: 300 px at 16 px.
const LIST_WIDTH: f32 = 18.75;
/// The list and details' minimum height side by side: 120 px at 16 px.
/// When the main area is shorter than the surface needs at this height, the
/// surface overflows into `context-main`'s scroll instead of clipping them.
const PANES_MIN_HEIGHT: f32 = 7.5;
/// The gap between the list and the details (`gap_3`).
const LIST_GAP: f32 = 0.75;
/// The narrowest details pane worth showing beside the list.
const DETAILS_MIN_WIDTH: f32 = 20.;
/// Stacked list and details heights: a few rows of list, a few fields of
/// details, each wholly visible in a 640x400 window at 16 px.
const STACKED_LIST_HEIGHT: f32 = 12.;
const STACKED_DETAILS_HEIGHT: f32 = 16.;
/// A detail field's label column: 150 px at 16 px.
const DETAIL_LABEL_WIDTH: f32 = 9.375;
/// The path field's minimum width before the Load and Choose buttons wrap
/// below it.
const PATH_INPUT_MIN_WIDTH: f32 = 12.;

/// Whether the list and details stack in one column that scrolls with
/// `context-main` (R13.6): when the main area is too narrow for both side by
/// side at the current rem size. Height needs no threshold: either way the
/// surface keeps its minimum height and overflows into `context-main`'s
/// scroll. Reads only the window's own layout facts.
fn stacked(window: &Window) -> bool {
    let rem = window.rem_size();
    let main_width = window.viewport_size().width - px(NAV_WIDTH) - rem * MAIN_PADDING_X;
    main_width < rem * (LIST_WIDTH + LIST_GAP + DETAILS_MIN_WIDTH)
}

/// First choice of each filter select: no filter. A keyboard user chooses it
/// to clear one filter. Catalog values are kebab-case, so these labels cannot
/// collide with one.
const ALL_PROVIDERS: &str = "All providers";
const ALL_HARNESSES: &str = "All harnesses";

/// A select's confirmed value as a filter: the "All" choice is no filter.
fn chosen(value: &Option<String>, all: &str) -> Option<String> {
    value.clone().filter(|value| value != all)
}

pub struct DesktopApp {
    engine: SharedEngine,
    state: PickerState,
    notice: Option<SharedString>,
    path_input: Entity<InputState>,
    nonterminal: Vec<OperationId>,
    browser: CatalogBrowser,
    list_focus: FocusHandle,
    list_scroll: UniformListScrollHandle,
    details_focus: FocusHandle,
    details_scroll: ScrollHandle,
    /// The main scrolling area, and the focus in it.
    in_view: InView,
    refresh_focus: FocusHandle,
    filters: Filters,
    options: Options,
    /// Filter choices changed with the data; the selects take them at the
    /// next render, which has the window they need.
    options_dirty: bool,
    search_input: Entity<InputState>,
    provider_select: Entity<Choices>,
    harness_select: Entity<Choices>,
    refreshing: bool,
    /// The last refresh outcome and its role: an alert when it failed.
    refresh_note: Option<(String, Role)>,
    /// The engine host whose source watch drives automatic refresh; `None`
    /// when no host was given or it failed to start.
    client: Option<EngineClient>,
    /// Why the host is unavailable, when its start failed.
    watch_unavailable: Option<String>,
    /// The context the Desktop asked the host to watch: the last loaded one.
    watch_requested: Option<ContextTag>,
    /// The highest watch sequence acted on for `watch_requested`.
    watch_seen: u64,
    /// The host's last reported status for `watch_requested`.
    watch_status: Option<SourceWatchStatus>,
    /// Set once an automatic refresh found the engine lock poisoned: no
    /// further automatic refresh is started or requested.
    watch_disabled: bool,
    /// A change arrived while a load or refresh held the engine; one
    /// automatic refresh follows it.
    pending_change: bool,
    surface: Surface,
    /// The validation surface (task 6.6). It shares the engine.
    jobs: Entity<Jobs>,
    /// True while a validation job may hold the source session on a
    /// background worker; nothing here takes the session on the UI thread
    /// then.
    session_held: Arc<AtomicBool>,
    /// The operation of the validation step that runs, held in `nonterminal`.
    jobs_operation: Option<OperationId>,
    /// A close that waits for the running step (R9.7).
    closing: Option<Closing>,
    /// The choice takes the focus when it appears, so a keyboard user is at
    /// it at once (R13.1).
    closing_focus: FocusHandle,
    closing_asked: bool,
    /// Asks for the record that a close waits for, again and again.
    record_retries: Option<Task<()>>,
    /// The engine was asked to stop [`STOP_LIMIT`] ago and has not.
    stop_overdue: bool,
    /// The focus of the close question's three buttons: wait, cancel, stay.
    closing_buttons: [FocusHandle; 4],
    /// The focus of the two surface buttons, in the order of `Surface::ALL`.
    nav_focus: [FocusHandle; 2],
    /// A search and a row choice that a validation job held back.
    search_held: bool,
    selection_held: Option<String>,
    window: AnyWindowHandle,
    _load: Option<Task<()>>,
    _prompt: Option<Task<()>>,
    _search: Option<Task<()>>,
    _refresh: Option<Task<()>>,
    _source_feed: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

/// Ready when the host has stopped.
type Stopped = Pin<Box<dyn Future<Output = ()>>>;

/// Wait on this thread until `stopped` is ready, for at most [`QUIT_LIMIT`].
/// The application is ending: there is no frame or input left to delay.
/// Returns what is not ready then.
fn wait_here(mut stopped: Stopped) -> Option<Stopped> {
    let until = Instant::now() + QUIT_LIMIT;
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    while stopped.as_mut().poll(&mut context).is_pending() {
        if Instant::now() >= until {
            return Some(stopped);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

impl DesktopApp {
    /// `saved` is validated exactly as a fresh selection is; an invalid one
    /// shows UNAVAILABLE with the picker, never a fallback to the launch folder.
    /// No engine host: automatic refresh is unavailable and Refresh is the
    /// only way to re-read the checkout.
    pub fn new(saved: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_engine(saved, None, window, cx)
    }

    /// As [`Self::new`], with the engine host whose source watch refreshes
    /// the loaded checkout automatically when its catalog changes. The host
    /// is owned off the UI thread by the caller; this view only asks it to
    /// watch, stops asking when released, and asks it to shut down (Wait)
    /// when the application quits.
    pub fn with_engine(
        saved: Option<PathBuf>,
        client: Option<EngineClient>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        Self::with_recording_engine(saved, client, None, window, cx)
    }

    /// As [`Self::with_engine`]. `unrecorded` is why the host has no journal,
    /// when it has none: the validation surface says it and starts nothing.
    pub fn with_recording_engine(
        saved: Option<PathBuf>,
        client: Option<EngineClient>,
        unrecorded: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let path_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Full path of a Vanguard Frontier Agentic checkout")
        });
        // Keyboard users start in the picker: focus the path field (R13.1).
        path_input.update(cx, |input, cx| input.focus(window, cx));
        let input_events = cx.subscribe_in(&path_input, window, |this, _, event, _, cx| {
            if let InputEvent::PressEnter { .. } = event {
                this.load_from_input(cx);
            }
        });
        let search_input = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let search_events = cx.subscribe_in(&search_input, window, |this, input, event, _, cx| {
            if let InputEvent::Change = event {
                // Kept exactly as typed (R3.7).
                this.filters.text = input.read(cx).value().to_string();
                this.start_search(cx);
            }
        });
        let provider_select =
            cx.new(|cx| SelectState::new(SearchableVec::new(Vec::new()), None, window, cx));
        let harness_select =
            cx.new(|cx| SelectState::new(SearchableVec::new(Vec::new()), None, window, cx));
        let provider_events = cx.subscribe_in(
            &provider_select,
            window,
            |this, _, event: &SelectEvent<SearchableVec<String>>, _, cx| {
                let SelectEvent::Confirm(value) = event;
                this.filters.provider = chosen(value, ALL_PROVIDERS);
                this.start_search(cx);
            },
        );
        let harness_events = cx.subscribe_in(
            &harness_select,
            window,
            |this, _, event: &SelectEvent<SearchableVec<String>>, _, cx| {
                let SelectEvent::Confirm(value) = event;
                this.filters.harness = chosen(value, ALL_HARNESSES);
                this.start_search(cx);
            },
        );
        let engine: SharedEngine = Arc::new(Mutex::new(search::Engine {
            session: SourceSession::new(),
            controller: Default::default(),
        }));
        let session_held = Arc::new(AtomicBool::new(false));
        let in_view = InView::default();
        let jobs = cx.new(|cx| {
            Jobs::new(
                Arc::clone(&engine),
                Arc::clone(&session_held),
                client.clone(),
                unrecorded,
                in_view.clone(),
                cx,
            )
        });
        let jobs_events = cx.subscribe(&jobs, |app, _, _: &JobsEvent, cx| app.jobs_changed(cx));
        let mut app = Self {
            engine,
            state: PickerState::NotConfigured,
            notice: None,
            path_input,
            nonterminal: Vec::new(),
            browser: CatalogBrowser::default(),
            // A tracked handle carries its own tab stop; GPUI ignores the
            // element's tab_index once an explicit handle is tracked.
            list_focus: cx.focus_handle().tab_stop(true),
            list_scroll: UniformListScrollHandle::new(),
            details_focus: cx.focus_handle().tab_stop(true),
            details_scroll: ScrollHandle::new(),
            in_view,
            refresh_focus: cx.focus_handle().tab_stop(true),
            filters: Filters::default(),
            options: Options::default(),
            options_dirty: false,
            search_input,
            provider_select,
            harness_select,
            refreshing: false,
            refresh_note: None,
            client: None,
            watch_unavailable: None,
            watch_requested: None,
            watch_seen: 0,
            watch_status: None,
            watch_disabled: false,
            pending_change: false,
            surface: Surface::Catalog,
            jobs,
            session_held,
            jobs_operation: None,
            closing: None,
            closing_focus: cx.focus_handle().tab_stop(true),
            closing_asked: false,
            record_retries: None,
            stop_overdue: false,
            closing_buttons: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            nav_focus: [
                cx.focus_handle().tab_stop(true),
                cx.focus_handle().tab_stop(true),
            ],
            search_held: false,
            selection_held: None,
            window: window.window_handle(),
            _load: None,
            _prompt: None,
            _search: None,
            _refresh: None,
            _source_feed: None,
            _subscriptions: vec![
                input_events,
                search_events,
                provider_events,
                harness_events,
                jobs_events,
            ],
        };
        if let Some(client) = client {
            app._source_feed = Some(engine_bridge::deliver_source_changes(
                client.source_changes(),
                cx,
                Self::source_changed,
                Self::source_feed_ended,
            ));
            // A released view stops asking; the host tears the watch down.
            app._subscriptions.push(cx.on_release(|app, _| {
                if let Some(client) = &app.client {
                    client.unwatch_source();
                }
            }));
            // GPUI clears the windows, then polls this for at most its
            // shutdown timeout (200 ms); the future owns the ticket.
            app._subscriptions.push(cx.on_app_quit(|app, cx| {
                let choice = app.quit_choice(cx);
                let jobs = app.jobs.read(cx);
                let needed = jobs.is_active() || jobs.has_unsaved_records();
                let stopped = app.client.as_ref().map(|client| -> Stopped {
                    let ticket = client.request_shutdown(choice);
                    Box::pin(async move {
                        let _ = ticket.wait().await;
                    })
                });
                // A running step needs longer than that to stop and to have
                // its end saved, and on macOS nothing runs after this.
                let stopped = if needed {
                    stopped.and_then(wait_here)
                } else {
                    stopped
                };
                async move {
                    if let Some(stopped) = stopped {
                        stopped.await;
                    }
                }
            }));
            app.client = Some(client);
        }
        if let Some(path) = saved {
            app.load(path, cx);
        }
        app
    }

    pub fn state(&self) -> &PickerState {
        &self.state
    }

    pub fn surface(&self) -> Surface {
        self.surface
    }

    /// The validation surface's state.
    pub fn jobs(&self) -> &Entity<Jobs> {
        &self.jobs
    }

    /// Show `surface` in the main area. The validation surface reads the
    /// gate definitions when it is first shown, never before.
    pub fn show_surface(&mut self, surface: Surface, cx: &mut Context<Self>) {
        self.surface = surface;
        let visible = surface == Surface::Validation;
        self.jobs
            .update(cx, |jobs, cx| jobs.set_visible(visible, cx));
        cx.notify();
    }

    /// Only a validation job holds the session: the data stays as it is.
    fn jobs_hold_session(&self) -> bool {
        !self.state.is_loading() && !self.refreshing && self.session_held.load(Ordering::Acquire)
    }

    /// A load, a refresh or a validation job holds the source session on a
    /// background worker. Nothing takes it on the UI thread then (R14.5).
    fn session_busy(&self) -> bool {
        self.state.is_loading() || self.refreshing || self.session_held.load(Ordering::Acquire)
    }

    /// The validation surface started or ended a job or a step. A running
    /// step is one of this context's nonterminal operations (R1.6).
    fn jobs_changed(&mut self, cx: &mut Context<Self>) {
        let running = self.jobs.read(cx).running_operation();
        if running != self.jobs_operation {
            if let Some(ended) = self.jobs_operation.take() {
                self.nonterminal.retain(|held| *held != ended);
                if !self.is_locked() && self.notice.as_deref() == Some(LOCKED_TEXT) {
                    self.notice = None;
                }
            }
            if let Some(started) = running {
                self.nonterminal.push(started);
                self.jobs_operation = Some(started);
            }
        }
        if running.is_none() && !self.jobs.read(cx).is_working() {
            match self.closing {
                // The step ended before a choice was made: nothing is left
                // to decide, and the window stays.
                Some(Closing::Asked) => self.closing = None,
                // The choice was to close after the step's end, which the
                // engine has now reported. Its record is saved first: the
                // application may not wait for that once it quits.
                Some(Closing::Waiting | Closing::Cancelling)
                    if !self.jobs.read(cx).has_unsaved_records() =>
                {
                    self.closing = None;
                    self.remove_window(cx);
                }
                Some(Closing::Waiting | Closing::Cancelling) => self.ask_for_record(cx),
                Some(Closing::Stopping) | None => {}
            }
        }
        // What a job held back happens now: the search (which also settles
        // the engine's selection for a view without one), then the choice
        // of a row, if the new result still shows it.
        if !self.session_busy() {
            let searched = std::mem::take(&mut self.search_held) || self.browser.is_pending();
            if searched {
                self.start_search(cx);
            }
            // A row chosen in a result that is being replaced is not chosen.
            if let Some(id) = self.selection_held.take()
                && !searched
                && self.browser.entity(&id).is_some()
            {
                self.select_entity(&id, cx);
            }
        }
        cx.notify();
    }

    /// What the host is asked when the application quits while this view
    /// still exists, which closing the window never does: that path has
    /// already waited for the step. GPUI offers no way to refuse such a quit
    /// (the Dock or the application menu on macOS), so no choice can be shown
    /// there; a running step is asked to stop rather than left running with
    /// nobody to see its end.
    pub fn quit_choice(&self, cx: &App) -> ShutdownChoice {
        if self.jobs.read(cx).is_active() {
            ShutdownChoice::Cancel
        } else {
            ShutdownChoice::Wait
        }
    }

    pub fn closing(&self) -> Option<Closing> {
        self.closing
    }

    /// The window was asked to close. `true` lets it close. While a
    /// validation step runs it stays, and the operator is asked to wait for
    /// the step or to cancel it (R9.7).
    pub fn should_close(&mut self, cx: &mut Context<Self>) -> bool {
        // The choice is made, and the window goes when the host has stopped.
        // The last record can be saved long before that.
        if self.closing == Some(Closing::Stopping) {
            self.closing_asked = true;
            cx.notify();
            return false;
        }
        // A Run whose answer is still out may start a step after this.
        let jobs = self.jobs.read(cx);
        let ask = match (jobs.is_active(), jobs.has_unsaved_records()) {
            (true, _) => Closing::Asked,
            // Nothing to choose but to wait for the record or not.
            (false, true) => Closing::Waiting,
            (false, false) => return true,
        };
        self.closing.get_or_insert(ask);
        self.ask_for_record(cx);
        self.closing_asked = true;
        cx.notify();
        false
    }

    /// The operator's answer to [`Self::should_close`]: close once the
    /// running step has ended, after asking the engine to cancel it or not.
    pub fn close_after_step(&mut self, cancel: bool, cx: &mut Context<Self>) {
        if matches!(self.closing, None | Some(Closing::Stopping)) {
            return;
        }
        self.closing = Some(if cancel {
            self.jobs.update(cx, |jobs, cx| jobs.cancel(cx));
            Closing::Cancelling
        } else {
            Closing::Waiting
        });
        cx.notify();
    }

    /// A close waits for nothing but a record. The engine saves an end once
    /// by itself and then only when it is asked.
    fn waits_for_record(&self, cx: &App) -> bool {
        let jobs = self.jobs.read(cx);
        matches!(self.closing, Some(Closing::Waiting | Closing::Cancelling))
            && !jobs.is_active()
            && jobs.has_unsaved_records()
    }

    fn ask_for_record(&mut self, cx: &mut Context<Self>) {
        if self.record_retries.is_some() || !self.waits_for_record(cx) {
            return;
        }
        self.record_retries = Some(cx.spawn(async move |this, cx| {
            loop {
                let asked = this.update(cx, |app, cx| {
                    let waits = app.waits_for_record(cx);
                    if waits {
                        app.jobs.update(cx, |jobs, cx| jobs.retry_records(cx));
                    } else {
                        app.record_retries = None;
                    }
                    waits
                });
                if !matches!(asked, Ok(true)) {
                    return;
                }
                cx.background_executor().timer(RETRY_PAUSE).await;
            }
        }));
    }

    fn remove_window(&self, cx: &mut Context<Self>) {
        let window = self.window;
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, _| window.remove_window());
        });
    }

    /// Whether a close that waits may be ended now: the engine gives no
    /// answer for the running step, or the step has ended and only its
    /// record is not saved. Neither need ever change.
    fn can_close_now(&self, cx: &App) -> bool {
        let jobs = self.jobs.read(cx);
        let waits = matches!(
            self.closing,
            Some(Closing::Asked | Closing::Waiting | Closing::Cancelling)
        );
        waits && (jobs.is_unanswered() || !jobs.is_active() && jobs.has_unsaved_records())
    }

    /// Close without the answer or the record the window waits for. The host
    /// is asked to stop, with the step if one runs, and the window closes
    /// when it has.
    pub fn close_now(&mut self, cx: &mut Context<Self>) {
        if !self.can_close_now(cx) {
            return;
        }
        let Some(client) = &self.client else {
            return self.remove_window(cx);
        };
        let ticket = client.request_shutdown(self.quit_choice(cx));
        cx.spawn(async move |this, cx| {
            let _ = ticket.wait().await;
            let _ = this.update(cx, |app, cx| app.remove_window(cx));
        })
        .detach();
        self.stopping(cx);
    }

    fn stopping(&mut self, cx: &mut Context<Self>) {
        self.closing = Some(Closing::Stopping);
        self.closing_asked = true;
        let limit = cx.background_executor().timer(STOP_LIMIT);
        cx.spawn(async move |this, cx| {
            limit.await;
            let _ = this.update(cx, |app, cx| {
                app.stop_overdue = true;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// The operator keeps the window open after all.
    pub fn keep_open(&mut self, cx: &mut Context<Self>) {
        if self.closing == Some(Closing::Stopping) {
            return;
        }
        self.closing = None;
        cx.notify();
    }

    /// The wait-or-cancel choice, while a close waits for the running step.
    fn closing_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let closing = self.closing?;
        let jobs = self.jobs.read(cx);
        let (unanswered, ended) = (jobs.is_unanswered(), !jobs.is_active());
        let now = self.can_close_now(cx);
        let text = match closing {
            Closing::Stopping if self.stop_overdue => {
                "The engine has not stopped yet. The window closes when it has. If you end the \
                 Desktop by force, a process of the step can go on running and a record can \
                 stay unsaved."
            }
            Closing::Stopping => "The engine was asked to stop. The window closes when it has.",
            _ if now && ended && jobs.cannot_save() => {
                "The step has ended and its record cannot be saved by this Desktop now. Closing \
                 leaves the step without a recorded end."
            }
            _ if now && ended => {
                "The step has ended and its record is not saved yet. The window closes when it \
                 is saved. Closing now can leave the step without a recorded end."
            }
            _ if unanswered => {
                "The engine gives no answer for the running step, so its end may never be \
                 reported here. Closing now asks the engine to stop the step."
            }
            Closing::Asked => {
                "A validation step is running. The window stays open until it has ended. Wait \
                 for it, or cancel it?"
            }
            Closing::Waiting => "The window closes when the running step has ended.",
            Closing::Cancelling => {
                "The running step was asked to cancel. The window closes when it has ended."
            }
        };
        let ring = cx.theme().ring;
        let mut bar = div()
            .id("closing-bar")
            .test_support()
            .track_focus(&self.closing_focus)
            .role(Role::Group)
            .aria_label("Closing the window")
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_2()
            .p_2()
            .border_1()
            .border_color(cx.theme().border)
            // It takes the focus by itself, so it shows that (R13.2).
            .focus(move |style| style.border_color(ring))
            .child(
                div()
                    .id("closing-text")
                    .role(Role::Alert)
                    .aria_label(text)
                    .text_sm()
                    .child(text)
                    .test_support(),
            );
        if closing == Closing::Asked {
            bar = bar
                .child(
                    Button::new("closing-wait")
                        .track_focus(&self.closing_buttons[0])
                        .label("Close when it has ended")
                        .small()
                        .on_click(cx.listener(|app, _, _, cx| app.close_after_step(false, cx))),
                )
                .child(
                    Button::new("closing-cancel")
                        .track_focus(&self.closing_buttons[1])
                        .label("Cancel the step, then close")
                        .small()
                        .on_click(cx.listener(|app, _, _, cx| app.close_after_step(true, cx))),
                );
        }
        if now {
            bar = bar.child(
                Button::new("closing-now")
                    .track_focus(&self.closing_buttons[3])
                    .label(if ended {
                        "Close without waiting for the record"
                    } else {
                        "Stop the step and close now"
                    })
                    .small()
                    .on_click(cx.listener(|app, _, _, cx| app.close_now(cx))),
            );
        }
        if closing == Closing::Stopping {
            return Some(bar.into_any_element());
        }
        Some(
            bar.child(
                Button::new("closing-stay")
                    .track_focus(&self.closing_buttons[2])
                    .label("Keep the window open")
                    .small()
                    .on_click(cx.listener(|app, _, _, cx| app.keep_open(cx))),
            )
            .into_any_element(),
        )
    }

    /// Tell the validation surface which checkout is loaded now.
    fn tell_jobs(&mut self, cx: &mut Context<Self>) {
        let context = self
            .state
            .loaded()
            .map(|snapshot| snapshot.context().clone());
        self.jobs
            .update(cx, |jobs, cx| jobs.source_observed(context.as_ref(), cx));
    }

    pub fn browser(&self) -> &CatalogBrowser {
        &self.browser
    }

    pub fn filters(&self) -> &Filters {
        &self.filters
    }

    pub fn filter_options(&self) -> &Options {
        &self.options
    }

    pub fn is_refreshing(&self) -> bool {
        self.refreshing
    }

    /// A source change arrived while a load or refresh held the engine; one
    /// automatic refresh follows when it finishes.
    pub fn is_change_pending(&self) -> bool {
        self.pending_change
    }

    /// The engine controller's selection, which a Preview's confirmation
    /// gate reads; `None` while the engine is busy or unusable.
    pub fn engine_selection(&self) -> Option<EntityId> {
        if self.session_busy() {
            return None;
        }
        search::lock(&self.engine)
            .ok()
            .and_then(|engine| search::selection(&engine))
    }

    /// Show one of the six collections of the loaded context.
    pub fn show_collection(&mut self, collection: Collection, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.state.loaded().cloned() {
            self.browser.show(collection, &snapshot);
            self.start_search(cx);
            cx.notify();
        }
    }

    /// Select an entity of the shown collection by its stable ID. The engine
    /// accepts only an ID of its current visible result (R3.6). Ignored while
    /// a load or refresh is replacing the data.
    pub fn select_entity(&mut self, id: &str, cx: &mut Context<Self>) {
        if self.session_busy() {
            // A validation job holds the session for a moment: the choice is
            // made when it lets go. A load or refresh replaces the data, and
            // a choice made in the old data is dropped with it.
            if self.jobs_hold_session() {
                if self.browser.collection().kind().is_none() {
                    // Providers are the Desktop's own list: no session.
                    self.browser.select_provider(id);
                    cx.notify();
                } else {
                    self.selection_held = Some(id.to_string());
                }
            }
            return;
        }
        self.selection_held = None;
        match self.browser.entity(id) {
            Some(entity) => {
                let chosen = search::lock(&self.engine)
                    .map(|mut engine| search::select(&mut engine, entity));
                match chosen {
                    Ok(selection) => self.browser.set_selection(selection.as_ref()),
                    Err(error) => self.notice = Some(error.into()),
                }
            }
            None => self.browser.select_provider(id),
        }
        cx.notify();
    }

    /// Run the shown collection's search with the current filters. The
    /// request is made here, in the order the operator changed the query;
    /// an obsolete result is rejected (R1.5). While a load or refresh holds
    /// the engine, the search waits: both search again when they finish.
    pub fn start_search(&mut self, cx: &mut Context<Self>) {
        if self.state.loaded().is_none() {
            return;
        }
        // Providers is derived by the Desktop and has no engine search.
        let kind = self.browser.collection().kind();
        if kind.is_some() {
            self.browser.await_search();
        }
        if self.session_busy() {
            self.search_held = true;
            cx.notify();
            return;
        }
        self.search_held = false;
        // The engine holds a selection only while the Desktop shows one, so
        // leaving a view, Providers included, never keeps it or brings it
        // back. Showing a view clears the Desktop's selection first.
        // A provider can be chosen before this, and the engine knows none.
        let cleared = kind.is_none() || self.browser.selected().is_none();
        let request = search::lock(&self.engine).map(|mut engine| {
            if cleared {
                engine.controller.clear_selection();
            }
            kind.map(|kind| search::request(&mut engine, self.filters.query(kind)))
        });
        let request = match request {
            Ok(None) => return,
            Ok(Some(Ok(request))) => request,
            Ok(Some(Err(error))) | Err(error) => {
                self.notice = Some(error.into());
                cx.notify();
                return;
            }
        };
        let engine = Arc::clone(&self.engine);
        let work = cx
            .background_executor()
            .spawn(async move { search::complete(&engine, request) });
        self._search = Some(cx.spawn(async move |this, cx| {
            let outcome = work.await;
            let _ = this.update(cx, |app, cx| app.finish_search(outcome, cx));
        }));
        cx.notify();
    }

    fn finish_search(&mut self, outcome: Outcome, cx: &mut Context<Self>) {
        match outcome {
            Outcome::Published {
                snapshot,
                sequence,
                query,
                entities,
            } => {
                // A load or refresh holds the engine and searches again when
                // it finishes: drop this result rather than wait on the lock
                // here, on the UI thread (R14.5).
                if self.session_busy() {
                    cx.notify();
                    return;
                }
                // A result for another snapshot, another collection or
                // filters the operator has since changed is not shown.
                let current = self
                    .state
                    .loaded()
                    .is_some_and(|shown| Arc::ptr_eq(shown, &snapshot))
                    && query == self.filters.query(query.collection);
                if current {
                    // Read the selection here, on the UI thread, so a newer
                    // selection is never replaced by one taken on a worker.
                    let selection = search::lock(&self.engine)
                        .ok()
                        .and_then(|engine| search::selection(&engine));
                    self.browser.publish(
                        &snapshot,
                        sequence,
                        query.collection,
                        &entities,
                        selection.as_ref(),
                    );
                }
            }
            Outcome::Rejected => {}
            Outcome::Failed(error) => self.notice = Some(error.into()),
        }
        cx.notify();
    }

    /// Re-read the selected checkout through the engine's reload path (R4.5).
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.state.is_loading() {
            self.notice = Some(BUSY_LOADING.into());
            cx.notify();
            return;
        }
        if self.refreshing || self.state.loaded().is_none() {
            return;
        }
        // Refresh is also how the operator re-arms a watch that stopped.
        if matches!(self.watch_status, Some(SourceWatchStatus::Failed(_)))
            && let Some(context) = self.watch_requested.clone()
        {
            self.request_watch(context);
        }
        self.start_refresh(Reload::Manual, cx);
    }

    /// The one reload path, for the operator's Refresh and for a source
    /// change alike. Only a manual refresh clears the note and the notice:
    /// an automatic one must not erase what the operator was told.
    fn start_refresh(&mut self, reload: Reload, cx: &mut Context<Self>) {
        self.refreshing = true;
        // A row chosen in the data this replaces is not chosen later.
        self.selection_held = None;
        if reload == Reload::Manual {
            self.refresh_note = None;
            // A notice about the previous data no longer applies.
            self.notice = None;
        }
        let engine = Arc::clone(&self.engine);
        let work = cx
            .background_executor()
            .spawn(async move { search::refresh(&engine, reload) });
        self._refresh = Some(cx.spawn(async move |this, cx| {
            let refreshed = work.await;
            let _ = this.update(cx, |app, cx| app.finish_refresh(refreshed, cx));
        }));
        cx.notify();
    }

    /// One observation of the engine host's source watch. A change for the
    /// loaded context starts one automatic refresh, or marks one pending
    /// while a load or refresh holds the engine. A change for any other
    /// context, or one already acted on, changes nothing.
    pub fn source_changed(&mut self, state: SourceWatchState, cx: &mut Context<Self>) {
        if self.watch_disabled {
            return;
        }
        if state.context == self.watch_requested {
            self.watch_status = Some(state.status.clone());
            cx.notify();
        }
        let Some(context) = state.context else {
            return;
        };
        if self.state.loaded().map(|snapshot| snapshot.context()) != Some(&context) {
            return;
        }
        if state.sequence <= self.watch_seen {
            return;
        }
        self.watch_seen = state.sequence;
        if state.status != SourceWatchStatus::Armed {
            return;
        }
        if self.state.is_loading() || self.refreshing {
            self.pending_change = true;
            cx.notify();
            return;
        }
        self.start_refresh(Reload::External(context), cx);
    }

    /// The host's source feed ended: its watch supervisor has stopped, so no
    /// change will be reported again. The line must say so rather than keep
    /// the last status; manual Refresh still works through the Desktop's
    /// own session.
    pub fn source_feed_ended(&mut self, cx: &mut Context<Self>) {
        if self.watch_unavailable.is_none() {
            self.watch_unavailable = Some(WATCH_ENDED.into());
        }
        self.watch_status = None;
        self.pending_change = false;
        cx.notify();
    }

    /// Ask the host to watch `context`, replacing any earlier request.
    fn request_watch(&mut self, context: ContextTag) {
        self.watch_requested = Some(context.clone());
        self.watch_seen = 0;
        self.pending_change = false;
        if self.watch_disabled || self.watch_unavailable.is_some() {
            return;
        }
        if let Some(client) = &self.client {
            self.watch_status = Some(match client.watch_source(context) {
                Ok(()) => SourceWatchStatus::Arming,
                Err(error) => SourceWatchStatus::Failed(error.to_string()),
            });
        }
    }

    fn finish_refresh(&mut self, refreshed: Refreshed, cx: &mut Context<Self>) {
        self.refreshing = false;
        let external = refreshed.reload != Reload::Manual;
        // A change for a context the engine no longer holds: nothing shown
        // changes, and no note is added.
        if refreshed.skipped {
            self.after_refresh(cx);
            return;
        }
        if external && refreshed.error.as_deref() == Some(search::POISONED) {
            // The engine is unusable: stop watching, say so once, keep what
            // is shown (no snapshot, so nothing changed).
            self.watch_disabled = true;
            self.pending_change = false;
            if let Some(client) = &self.client {
                client.unwatch_source();
            }
            self.refresh_note = Some((
                format!(
                    "Automatic refresh failed: {}.",
                    inert(search::POISONED.trim_end_matches('.'))
                ),
                Role::Alert,
            ));
            self.after_refresh(cx);
            return;
        }
        let usable = refreshed.snapshot.is_some();
        if let Some(snapshot) = refreshed.snapshot {
            self.adopt(&snapshot);
            match &mut self.state {
                // An automatic refresh of the kept context after a failed
                // switch: the UNAVAILABLE reason and path stay, the kept
                // data is the new one.
                PickerState::Unavailable {
                    previous: Some(previous),
                    ..
                } if external => *previous = snapshot,
                state => *state = PickerState::Loaded(snapshot),
            }
        }
        // The engine already dropped a selection whose entity is gone. With
        // no snapshot (the engine is unusable) nothing changed: keep it.
        if usable {
            self.browser.set_selection(refreshed.selection.as_ref());
        }
        let current = self
            .state
            .loaded()
            .is_some_and(|snapshot| snapshot.is_current_data());
        let role = if refreshed.error.is_some() {
            Role::Alert
        } else {
            Role::Status
        };
        let note = if external {
            match (&refreshed.error, refreshed.changed) {
                (Some(error), true) => Some(format!(
                    "Automatic refresh failed: {}. The last loaded data is kept and marked STALE.",
                    inert(error.trim_end_matches('.'))
                )),
                (Some(error), false) => Some(format!(
                    "Automatic refresh failed: {}.",
                    inert(error.trim_end_matches('.'))
                )),
                (None, true) if !current => Some(
                    "Refreshed automatically, but not all catalog data is current: see the \
                     problems listed."
                        .to_string(),
                ),
                (None, true) => Some("Refreshed automatically: the catalog changed.".to_string()),
                // Nothing changed: the earlier note stays (R4.4).
                (None, false) => None,
            }
        } else {
            Some(match (&refreshed.error, refreshed.changed) {
                // A source-level failure: the engine kept the last data, stale.
                (Some(error), true) => format!(
                    "Refresh failed: {}. The last loaded data is kept and marked STALE.",
                    inert(error.trim_end_matches('.'))
                ),
                (Some(error), false) => {
                    format!("Refresh failed: {}.", inert(error.trim_end_matches('.')))
                }
                (None, _) if !current => {
                    "Refreshed, but not all catalog data is current: see the problems listed."
                        .to_string()
                }
                (None, true) => "Refreshed: the catalog changed.".to_string(),
                (None, false) => "Refreshed: no changes.".to_string(),
            })
        };
        if let Some(note) = note {
            self.refresh_note = Some((note, role));
        }
        self.after_refresh(cx);
    }

    /// After any refresh: one automatic refresh for a change that arrived
    /// meanwhile, then the search the refresh held.
    fn after_refresh(&mut self, cx: &mut Context<Self>) {
        self.tell_jobs(cx);
        if std::mem::take(&mut self.pending_change) && !self.watch_disabled {
            let loaded = self.state.loaded().map(|snapshot| snapshot.context());
            if let Some(context) = self.watch_requested.clone()
                && loaded == Some(&context)
            {
                self.start_refresh(Reload::External(context), cx);
            }
        }
        self.start_search(cx);
        cx.notify();
    }

    /// Take a newly published snapshot: bind the browser and update the
    /// filter choices, clearing a choice the data no longer offers.
    fn adopt(&mut self, snapshot: &Arc<CatalogSnapshot>) {
        self.browser.sync(snapshot);
        let options = Options::from_store(snapshot.catalog());
        if options != self.options {
            self.options = options;
            self.options_dirty = true;
        }
        let dropped = self.filters.retain_offered(&self.options);
        if !dropped.is_empty() {
            self.options_dirty = true;
            self.notice = Some(dropped.join(" ").into());
        }
    }

    /// Clear the search text and both filters.
    fn clear_filters(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.filters = Filters::default();
        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.options_dirty = true;
        self.start_search(cx);
    }

    /// Give the selects the current choices and chosen values.
    fn apply_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.options_dirty) {
            return;
        }
        for (select, all, values, chosen) in [
            (
                self.provider_select.clone(),
                ALL_PROVIDERS,
                &self.options.providers,
                self.filters.provider.clone(),
            ),
            (
                self.harness_select.clone(),
                ALL_HARNESSES,
                &self.options.harnesses,
                self.filters.harness.clone(),
            ),
        ] {
            let items: Vec<String> = std::iter::once(all.to_string())
                .chain(values.iter().cloned())
                .collect();
            select.update(cx, |select, cx| {
                select.set_items(SearchableVec::new(items), window, cx);
                match &chosen {
                    Some(value) => select.set_selected_value(value, window, cx),
                    None => select.set_selected_index(Some(IndexPath::new(0)), window, cx),
                }
            });
        }
    }

    pub fn is_locked(&self) -> bool {
        !self.nonterminal.is_empty()
    }

    fn controls_disabled(&self) -> bool {
        self.is_locked() || self.state.is_loading()
    }

    /// Start one load of an explicit path. Refused while locked or loading.
    pub fn load(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        // A row chosen in the data this replaces is not chosen later.
        self.selection_held = None;
        if self.is_locked() {
            self.notice = Some(LOCKED_TEXT.into());
            cx.notify();
            return;
        }
        if self.state.is_loading() {
            self.notice = Some(BUSY_LOADING.into());
            cx.notify();
            return;
        }
        if self.refreshing {
            self.notice = Some(BUSY_REFRESHING.into());
            cx.notify();
            return;
        }
        self.notice = None;
        let previous = self.state.loaded().cloned();
        self.state = PickerState::Loading {
            path: path.clone(),
            previous,
        };
        let engine = Arc::clone(&self.engine);
        let target = path.clone();
        let work = cx.background_executor().spawn(async move {
            match search::lock(&engine) {
                Ok(mut engine) => engine.session.select(&target),
                Err(_) => Err(SessionError::SourceUnavailable {
                    path: target,
                    reason: "the session failed earlier; restart the Desktop",
                }),
            }
        });
        self._load = Some(cx.spawn(async move |this, cx| {
            let result = work.await;
            let _ = this.update(cx, |app, cx| app.finish_load(path, result, cx));
        }));
        cx.notify();
    }

    fn finish_load(
        &mut self,
        path: PathBuf,
        result: Result<Arc<CatalogSnapshot>, SessionError>,
        cx: &mut Context<Self>,
    ) {
        let previous = self.state.loaded().cloned();
        // A change for the kept context that arrived during the load. It
        // is replayed once unless the load replaced that context: a new
        // context's watch re-observes it once armed.
        let pending = std::mem::take(&mut self.pending_change);
        let kept = previous.as_ref().map(|snapshot| snapshot.context().clone());
        let mut replay = None;
        self.state = match result {
            Ok(snapshot) => {
                self.refresh_note = None;
                self.adopt(&snapshot);
                if self.watch_requested.as_ref() == Some(snapshot.context()) {
                    // The same context (an alias): its watch stays.
                    replay = kept.filter(|_| pending);
                } else {
                    self.request_watch(snapshot.context().clone());
                }
                PickerState::Loaded(snapshot)
            }
            Err(SessionError::Busy) => {
                self.notice = Some(LOCKED_TEXT.into());
                replay = kept.filter(|_| pending);
                match previous {
                    Some(snapshot) => PickerState::Loaded(snapshot),
                    None => PickerState::NotConfigured,
                }
            }
            Err(error) => {
                replay = kept.filter(|_| pending);
                PickerState::Unavailable {
                    reason: failure_text(&path, &error),
                    path,
                    previous,
                }
            }
        };
        if let Some(context) = replay.filter(|_| !self.watch_disabled) {
            self.start_refresh(Reload::External(context), cx);
        }
        // A failed load keeps the previous context; searches held during
        // the load run against it (after the replayed refresh, if any).
        if self.state.loaded().is_some() {
            self.start_search(cx);
        }
        self.tell_jobs(cx);
        cx.notify();
    }

    fn load_from_input(&mut self, cx: &mut Context<Self>) {
        let text = self.path_input.read(cx).value().trim().to_string();
        if text.is_empty() {
            self.notice = Some("Enter a folder path first, or choose a folder.".into());
            cx.notify();
            return;
        }
        self.load(PathBuf::from(text), cx);
    }

    /// The native folder dialog opens only on this explicit action.
    fn choose_folder(&mut self, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select checkout".into()),
        });
        self._prompt = Some(cx.spawn(async move |this, cx| {
            let chosen = answer.await;
            let _ = this.update(cx, |app, cx| match chosen {
                Ok(Ok(Some(mut paths))) => {
                    if let Some(path) = paths.pop() {
                        app.load(path, cx);
                    }
                }
                Ok(Ok(None)) | Err(_) => {}
                Ok(Err(error)) => {
                    app.notice = Some(
                        format!("The folder dialog failed: {error}. Enter the path instead.")
                            .into(),
                    );
                    cx.notify();
                }
            });
        }));
    }

    /// Register an operation against the current context (R1.6). Later tasks
    /// call this when they start work; the engine refuses replacement until
    /// every registered operation is terminal.
    pub fn register_operation(
        &mut self,
        cx: &mut Context<Self>,
    ) -> Result<OperationId, SessionError> {
        if self.session_busy() {
            return Err(SessionError::Busy);
        }
        let id = self.with_session(|session| session.register_operation())?;
        self.nonterminal.push(id);
        cx.notify();
        Ok(id)
    }

    pub fn transition_operation(
        &mut self,
        id: OperationId,
        next: OperationStatus,
        cx: &mut Context<Self>,
    ) -> Result<(), SessionError> {
        if self.session_busy() {
            return Err(SessionError::Busy);
        }
        self.with_session(|session| session.transition_operation(id, next))?;
        if !is_nonterminal(next) {
            self.nonterminal.retain(|held| *held != id);
            if !self.is_locked() && self.notice.as_deref() == Some(LOCKED_TEXT) {
                self.notice = None;
            }
        }
        cx.notify();
        Ok(())
    }

    // Never reached while a load or refresh holds the lock: callers refuse
    // then, as do `finish_search` and `engine_selection`. Searches hold it
    // only briefly, outside `execute`.
    fn with_session<R>(
        &self,
        f: impl FnOnce(&mut SourceSession) -> Result<R, SessionError>,
    ) -> Result<R, SessionError> {
        let mut engine = search::lock(&self.engine).map_err(|_| SessionError::NoSource)?;
        f(&mut engine.session)
    }

    fn context_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (border, secondary, muted) = (theme.border, theme.secondary, theme.muted_foreground);
        let (path_text, path_label) = match &self.state {
            PickerState::NotConfigured => (
                "No checkout selected".to_string(),
                "Checkout: none selected".to_string(),
            ),
            PickerState::Loading { path, .. } | PickerState::Unavailable { path, .. } => {
                let text = path.display().to_string();
                (text.clone(), format!("Checkout: {text}"))
            }
            PickerState::Loaded(snapshot) => {
                let text = snapshot.context().source().root().display().to_string();
                (text.clone(), format!("Checkout: {text}"))
            }
        };
        let status = self.state.status().word();
        let disabled = self.controls_disabled();
        div()
            .id("context-bar")
            .flex()
            .flex_col()
            .gap_1()
            .px_3()
            .py_2()
            .border_b_1()
            .border_color(border)
            .bg(secondary)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(div().text_sm().text_color(muted).child("Checkout"))
                    .child(
                        div()
                            .id("checkout-path")
                            // Static text: AT reads a label node's value.
                            .role(Role::Label)
                            .aria_value(path_label)
                            .flex_1()
                            // A long path gives way, never the status after
                            // it (hidden overflow lets it shrink); the path's
                            // end is kept and AT reads it all.
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis_start()
                            .text_sm()
                            .child(path_text)
                            .test_support(),
                    )
                    .child(
                        div()
                            .id("checkout-status")
                            .role(Role::Status)
                            .aria_label(format!("Status: {status}"))
                            .text_sm()
                            .child(status)
                            .test_support(),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    // The buttons wrap below the field rather than squeeze it.
                    .flex_wrap()
                    .gap_2()
                    .child(
                        div().flex_1().min_w(rems(PATH_INPUT_MIN_WIDTH)).child(
                            Input::new(&self.path_input)
                                .id("checkout-path-input")
                                .aria_label("Checkout folder path")
                                .small()
                                .disabled(disabled),
                        ),
                    )
                    .child(
                        Button::new("load-checkout")
                            .label("Load path")
                            .small()
                            .disabled(disabled)
                            .on_click(cx.listener(|this, _, _, cx| this.load_from_input(cx))),
                    )
                    .child(
                        Button::new("choose-checkout")
                            .label("Choose folder…")
                            .primary()
                            .small()
                            // Not seen at rest. Kit gives a border the ring color on
                            // focus; its soft band alone is below 3:1 (owner, 2026-12-22).
                            .border_1()
                            .disabled(disabled)
                            .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
                    ),
            )
    }

    /// The notice line and its role: an alert for an unavailable checkout,
    /// a status otherwise.
    fn notice_text(&self) -> Option<(String, Role)> {
        if self.is_locked() {
            return Some((LOCKED_TEXT.to_string(), Role::Status));
        }
        if let Some(notice) = &self.notice {
            return Some((notice.to_string(), Role::Status));
        }
        match &self.state {
            PickerState::NotConfigured => Some((
                "No checkout selected. Choose a folder to load its catalog.".into(),
                Role::Status,
            )),
            PickerState::Loading { path, .. } => {
                Some((format!("Loading {}.", path.display()), Role::Status))
            }
            PickerState::Unavailable {
                reason, previous, ..
            } => Some((
                match previous {
                    Some(kept) => format!(
                        "UNAVAILABLE: {reason} Choose another folder. {} stays loaded.",
                        kept.context().source().root().display()
                    ),
                    None => {
                        format!("UNAVAILABLE: {reason} Choose another folder or correct the path.")
                    }
                },
                Role::Alert,
            )),
            PickerState::Loaded(_) => None,
        }
    }

    fn context_summary(&self, stacked: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let mut main = div()
            .id("context-main")
            .flex_1()
            // Long catalog text (paths, issues) must not widen the window's
            // content past the viewport and push controls out of reach.
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .min_h_0()
            .track_scroll(self.in_view.region())
            .overflow_y_scroll()
            .on_key_down(cx.listener(|app, event: &KeyDownEvent, _, cx| {
                app.page_key(&event.keystroke.key, cx)
            }));
        if let Some((text, role)) = self.notice_text() {
            main = main.child(
                div()
                    .id("checkout-notice")
                    .role(role)
                    .aria_label(text.clone())
                    .text_sm()
                    .child(text)
                    .test_support(),
            );
        }
        if let Some(snapshot) = self.state.loaded() {
            main = main
                .child(
                    div()
                        .id("context-identity")
                        .role(Role::Label)
                        .aria_value(format!(
                            "Loaded checkout {}, revision {}, {}",
                            snapshot.context().source().root().display(),
                            snapshot.revision(),
                            context_status(snapshot).word()
                        ))
                        .text_sm()
                        .text_color(muted)
                        .child(format!(
                            "Loaded {}  ·  revision {}",
                            snapshot.context().source().root().display(),
                            snapshot.revision()
                        ))
                        .test_support(),
                )
                .child(self.freshness_row(snapshot, cx));
        }
        let main = match (self.surface, self.state.loaded()) {
            (Surface::Validation, _) => main.child(self.jobs.clone()),
            (Surface::Catalog, Some(snapshot)) => {
                main.child(self.catalog_surface(snapshot, stacked, cx))
            }
            (Surface::Catalog, None) => main,
        };
        // The close question stays above the scrolling area, so it is in
        // view wherever that area is scrolled to.
        div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .children(
                self.closing_bar(cx)
                    .map(|bar| div().flex_none().p_3().pb_0().child(bar)),
            )
            .child(main)
    }

    /// Revision, observation time, every file that is not current, the last
    /// refresh outcome and the Refresh action (R4.1-R4.3, R4.5).
    fn freshness_row(
        &self,
        snapshot: &Arc<CatalogSnapshot>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let summary = freshness::summary(snapshot);
        let problems = freshness::problems(snapshot);
        let busy = self.refreshing || self.state.is_loading();
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("catalog-freshness")
                            .role(Role::Status)
                            .aria_label(summary.clone())
                            .flex_1()
                            // The summary wraps; it never pushes Refresh out.
                            .min_w_0()
                            .text_sm()
                            .text_color(muted)
                            .child(summary)
                            .test_support(),
                    )
                    .child(
                        self.in_view.around(
                            &self.refresh_focus,
                            Button::new("refresh-catalog")
                                .track_focus(&self.refresh_focus)
                                .label(if self.refreshing {
                                    "Refreshing…"
                                } else {
                                    "Refresh"
                                })
                                .accessibility_label(if self.refreshing {
                                    "Refresh: refreshing"
                                } else {
                                    "Refresh the catalog from this checkout"
                                })
                                .small()
                                .disabled(busy)
                                .on_click(cx.listener(|app, _, _, cx| app.refresh(cx))),
                        ),
                    ),
            )
            .when(!problems.is_empty(), |row| {
                let text = problems.join(" ");
                row.child(
                    div()
                        .id("catalog-problems")
                        .role(Role::Alert)
                        .aria_label(text.clone())
                        .w_full()
                        .overflow_hidden()
                        .text_sm()
                        .child(text)
                        .test_support(),
                )
            })
            .when_some(self.refresh_note.clone(), |row, (note, role)| {
                row.child(
                    div()
                        .id("refresh-note")
                        .role(role)
                        .aria_label(note.clone())
                        .w_full()
                        .overflow_hidden()
                        .text_sm()
                        .child(note)
                        .test_support(),
                )
            })
            .child({
                let text = self.auto_refresh_text();
                div()
                    .id("auto-refresh")
                    .role(Role::Status)
                    .aria_label(text.clone())
                    .w_full()
                    .text_sm()
                    .text_color(muted)
                    .child(text)
                    .test_support()
            })
    }

    /// Whether the host's source watch is refreshing this checkout
    /// automatically, and what to do when it is not. Inert text.
    fn auto_refresh_text(&self) -> String {
        if self.watch_disabled {
            return format!(
                "Automatic refresh: off. {}.",
                inert(search::POISONED.trim_end_matches('.'))
            );
        }
        if self.client.is_none() || self.watch_unavailable.is_some() {
            return match &self.watch_unavailable {
                Some(reason) => format!(
                    "Automatic refresh: unavailable: {}. Use Refresh.",
                    inert(reason.trim_end_matches('.'))
                ),
                None => "Automatic refresh: unavailable. Use Refresh.".to_string(),
            };
        }
        match &self.watch_status {
            Some(SourceWatchStatus::Armed) => "Automatic refresh: on".to_string(),
            Some(SourceWatchStatus::Failed(reason)) => format!(
                "Automatic refresh: off: {}. Use Refresh.",
                inert(reason.trim_end_matches('.'))
            ),
            Some(SourceWatchStatus::Idle) => "Automatic refresh: off. Use Refresh.".to_string(),
            Some(SourceWatchStatus::Arming) | None => "Automatic refresh: starting".to_string(),
        }
    }

    /// Listbox keys: the list is one Tab stop and the arrows move the
    /// selection, scrolling it into view, so every row is reachable (R13.1).
    fn list_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let last = match self.browser.rows().len() {
            0 => return,
            len => len - 1,
        };
        // A row chosen while a job holds the session is the current one.
        let held = self.selection_held.as_deref();
        let current = held
            .and_then(|held| self.browser.rows().iter().position(|row| row.id == held))
            .or_else(|| self.browser.selected_index());
        let next = match key {
            "down" => current.map_or(0, |ix| (ix + 1).min(last)),
            "up" => current.map_or(0, |ix| ix.saturating_sub(1)),
            "home" => 0,
            "end" => last,
            _ => return,
        };
        let id = self.browser.rows()[next].id.clone();
        self.select_entity(&id, cx);
        // While a search is pending the engine refuses the move; then the
        // list stays where it is.
        if self.browser.selected_index() == Some(next)
            || self.selection_held.as_deref() == Some(id.as_str())
        {
            self.list_scroll
                .scroll_to_item(next, ScrollStrategy::Nearest);
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// The details panel is a Tab stop that scrolls with the keyboard.
    fn details_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let offset = self.details_scroll.offset();
        let max = self.details_scroll.max_offset().y;
        let page = (self.details_scroll.bounds().size.height - px(24.)).max(px(24.));
        let y = match key {
            "down" => offset.y - px(24.),
            "up" => offset.y + px(24.),
            "pagedown" => offset.y - page,
            "pageup" => offset.y + page,
            "home" => px(0.),
            "end" => -max,
            _ => return,
        };
        self.details_scroll
            .set_offset(point(offset.x, y.clamp(-max, px(0.))));
        cx.stop_propagation();
        cx.notify();
    }

    /// Page Up and Page Down scroll the main area, unless the focused region
    /// took the key: its text has no other way into view by keyboard (R13.1).
    fn page_key(&mut self, key: &str, cx: &mut Context<Self>) {
        let region = self.in_view.region();
        let offset = region.offset();
        let page = (region.bounds().size.height - px(48.)).max(px(24.));
        let y = match key {
            "pagedown" => offset.y - page,
            "pageup" => offset.y + page,
            _ => return,
        };
        region.set_offset(point(offset.x, y.clamp(-region.max_offset().y, px(0.))));
        cx.stop_propagation();
        cx.notify();
    }

    fn catalog_surface(
        &self,
        snapshot: &Arc<CatalogSnapshot>,
        stacked: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (border, muted, ring) = {
            let theme = cx.theme();
            (theme.border, theme.muted_foreground, theme.ring)
        };
        let shown = self.browser.collection();
        let (tab_fg, tab_selected, tab_hover, tab_hover_fg, radius) = {
            let theme = cx.theme();
            let hover = if theme.mode.is_dark() {
                theme.accent.opacity(0.5)
            } else {
                theme.accent
            };
            (
                theme.secondary_foreground,
                theme.secondary_active,
                hover,
                theme.accent_foreground,
                theme.radius,
            )
        };
        // Kit's styled Button cannot carry a selected state for AT, so each
        // collection is Kit's unstyled Button with the tab role, styled like
        // a small ghost button. It keeps the Button's focus, Tab stop and
        // Enter/Space activation (R13.1).
        let tabs = Collection::ALL.iter().enumerate().map(|(ix, &collection)| {
            let (status, count) = collection_status(snapshot, collection);
            let word = status.word();
            let is_shown = collection == shown;
            BaseButton::new(SharedString::from(format!(
                "collection-{}",
                collection.key()
            )))
            .role(Role::Tab)
            .accessibility_label(format!("{}: {count}, {word}", collection.name()))
            .aria_selected(is_shown)
            .aria_position_in_set(ix + 1)
            .aria_size_of_set(Collection::ALL.len())
            .h_6()
            .px_2()
            .rounded(radius)
            .border_1()
            .border_color(gpui_kit::transparent_black())
            .text_sm()
            .text_color(tab_fg)
            .when(is_shown, |tab| tab.bg(tab_selected))
            .hover(move |style| style.bg(tab_hover).text_color(tab_hover_fg))
            .focus(move |style| style.border_color(ring))
            .child(format!("{} {count}", collection.name()))
            .on_click(cx.listener(move |app, _, _, cx| app.show_collection(collection, cx)))
        });
        let (status, count) = collection_status(snapshot, shown);
        let name = shown.name();
        let searched = shown.kind().is_some();
        let shown_rows = self.browser.rows().len();
        // Rows from the previous search stay in view until the new result
        // arrives; say so rather than present them as current.
        let updating = shown_rows > 0 && self.browser.is_pending();
        let empty_text = match status {
            DataStatus::Unavailable => Some(format!(
                "UNAVAILABLE: {name} could not be loaded from this checkout. The other collections stay available."
            )),
            DataStatus::Empty => Some(format!(
                "EMPTY: this checkout has no {}.",
                name.to_lowercase()
            )),
            // Zero rows from incomplete data is never shown as empty data.
            other if count == 0 => Some(format!(
                "{}: no {} could be read from this checkout.",
                other.word(),
                name.to_lowercase()
            )),
            _ if shown_rows == 0 && self.browser.is_pending() => {
                Some(format!("Searching {}…", name.to_lowercase()))
            }
            // Records exist but the search excluded all of them (R3.4).
            other if shown_rows == 0 && searched => Some(match other {
                DataStatus::Current => no_match(shown, &self.filters),
                _ => format!(
                    "{} The shown {} are {}.",
                    no_match(shown, &self.filters),
                    name.to_lowercase(),
                    other.word()
                ),
            }),
            _ => None,
        };
        let providers_view = !searched;
        let (no_providers, no_harnesses) = (
            self.options.providers.is_empty(),
            self.options.harnesses.is_empty(),
        );
        let filter_note = if providers_view {
            Some(
                "Providers are derived from agents; search and filters apply to the other collections.",
            )
        } else if no_providers || no_harnesses {
            Some(
                "Provider and harness choices come from agents; with no agents loaded there are none to choose.",
            )
        } else {
            None
        };
        // Controls keep their widths and wrap onto further lines; none is
        // squeezed or pushed out of the main area (R13.6).
        let filter_bar = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(
                div().w(rems(SEARCH_WIDTH)).max_w_full().child(
                    Input::new(&self.search_input)
                        .id("catalog-search")
                        .aria_label(format!("Search {}", name.to_lowercase()))
                        .small()
                        .disabled(providers_view),
                ),
            )
            // Kit's Select fills its parent, so the width is the wrapper's.
            .child(
                div().w(rems(SELECT_WIDTH)).max_w_full().child(
                    Select::new(&self.provider_select)
                        .id("filter-provider")
                        .accessibility_label("Provider filter")
                        .placeholder("All providers")
                        .title_prefix("Provider: ")
                        .cleanable(true)
                        .small()
                        .disabled(providers_view || no_providers)
                        .w_full(),
                ),
            )
            .child(
                div().w(rems(SELECT_WIDTH)).max_w_full().child(
                    Select::new(&self.harness_select)
                        .id("filter-harness")
                        .accessibility_label("Harness filter")
                        .placeholder("All harnesses")
                        .title_prefix("Harness: ")
                        .cleanable(true)
                        .small()
                        .disabled(providers_view || no_harnesses)
                        .w_full(),
                ),
            )
            .child(
                Button::new("clear-filters")
                    .label("Clear filters")
                    .small()
                    .ghost()
                    // The focus line, as on "Choose folder".
                    .border_1()
                    .disabled(providers_view || self.filters.is_empty())
                    .on_click(cx.listener(|app, _, window, cx| app.clear_filters(window, cx))),
            )
            .when_some(filter_note, |bar, note| {
                bar.child(
                    div()
                        .id("filter-note")
                        .role(Role::Label)
                        .aria_value(note)
                        // Its own line under the controls.
                        .w_full()
                        .text_sm()
                        .text_color(muted)
                        .child(note)
                        .test_support(),
                )
            });
        let list = match empty_text {
            Some(text) => div()
                .id("collection-state")
                .role(Role::Status)
                .aria_label(text.clone())
                .text_sm()
                .child(text)
                .test_support()
                .into_any_element(),
            None => div()
                .id("entity-list-region")
                // Kit observes a focus binding only through its wrapper.
                .test_support()
                .track_focus(&self.list_focus)
                .tab_index(0)
                // Listbox pattern: focus stays on the list; the selected row
                // is reported to AT as the active descendant.
                .role(Role::ListBox)
                .aria_label(if updating {
                    format!(
                        "{name} entries, {shown_rows} shown from the previous search, updating."
                    )
                } else {
                    format!("{name} entries, {shown_rows} shown. Arrow keys move the selection.")
                })
                .h_full()
                .border_1()
                .border_color(border)
                .focus(move |style| style.border_color(ring))
                .on_key_down(cx.listener(|app, event: &KeyDownEvent, _, cx| {
                    app.list_key(&event.keystroke.key, cx)
                }))
                .child(
                    uniform_list(
                        "entity-list",
                        self.browser.rows().len(),
                        cx.processor(|app, range: Range<usize>, _, cx| app.option_rows(range, cx)),
                    )
                    .track_scroll(&self.list_scroll)
                    .h_full(),
                )
                .into_any_element(),
        };
        // The surface grows into the main area's free height. Its automatic
        // minimum height (no `min_h_0`) keeps it from shrinking below its
        // content: tabs, wrapped filters and the panes at their minimum, so
        // a main area too short for that scrolls instead of clipping the
        // panes (R13.6). Side by side, the panes start at their minimum
        // height, a definite size, so a selection's long details never
        // stretch them; they grow into the free height, and the list and
        // details scroll inside them. Stacked, each pane has a fixed height.
        let surface = div().flex_grow(1.);
        let list_column = if stacked {
            div().w_full().h(rems(STACKED_LIST_HEIGHT)).flex_none()
        } else {
            div()
                .w(rems(LIST_WIDTH))
                .flex_none()
                .border_r_1()
                .border_color(border)
                .pr_2()
        };
        let panes = if stacked {
            div().flex().flex_col()
        } else {
            div()
                .h(rems(PANES_MIN_HEIGHT))
                .flex_grow(1.)
                .flex()
                .flex_row()
        };
        surface
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("collection-tabs")
                    .role(Role::TabList)
                    .aria_label("Collections")
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .gap_1()
                    .children(tabs)
                    .test_support(),
            )
            .child(filter_bar)
            .when(updating, |column| {
                let text = format!(
                    "Updating {}: the rows shown are from the previous search.",
                    name.to_lowercase()
                );
                column.child(
                    div()
                        .id("list-updating")
                        .role(Role::Status)
                        .aria_label(text.clone())
                        .text_sm()
                        .text_color(muted)
                        .child(text)
                        .test_support(),
                )
            })
            .child(
                panes
                    .gap_3()
                    .child(list_column.child(list))
                    .child(self.entity_details(snapshot, stacked, muted, border, ring, cx)),
            )
    }

    /// One listbox option per shown row. Kit's Button cannot carry a
    /// selected state, so options are GPUI elements with the option role,
    /// the selected state and, for the selection, the active descendant.
    fn option_rows(&mut self, range: Range<usize>, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let theme = cx.theme();
        let (selected_bg, selected_fg, hover_bg) =
            (theme.accent, theme.accent_foreground, theme.secondary);
        let key = self.browser.collection().key();
        let selected = self.browser.selected_index();
        // The row count can change between layout and this call.
        let range =
            range.start.min(self.browser.rows().len())..range.end.min(self.browser.rows().len());
        let start = range.start;
        self.browser.rows()[range]
            .iter()
            .enumerate()
            .map(|(offset, row)| {
                let is_selected = selected == Some(start + offset);
                let id = row.id.clone();
                div()
                    .id(SharedString::from(format!("row-{key}-{}", row.id)))
                    .role(Role::ListBoxOption)
                    .aria_label(format!("{} ({})", row.title, row.id))
                    .aria_selected(is_selected)
                    .when(is_selected, |option| option.aria_active_descendant())
                    .w_full()
                    .px_2()
                    .py_0p5()
                    .rounded_sm()
                    .text_sm()
                    .cursor_pointer()
                    .hover(move |style| style.bg(hover_bg))
                    .when(is_selected, |option| {
                        option.bg(selected_bg).text_color(selected_fg)
                    })
                    .on_click(cx.listener(move |app, _, _, cx| app.select_entity(&id, cx)))
                    .child(row.title.clone())
                    .test_support()
                    .into_any_element()
            })
            .collect()
    }

    fn entity_details(
        &self,
        snapshot: &Arc<CatalogSnapshot>,
        stacked: bool,
        muted: Hsla,
        border: Hsla,
        ring: Hsla,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let panel = div()
            .id("entity-details")
            .test_support()
            .track_focus(&self.details_focus)
            .tab_index(0)
            .role(Role::Region)
            .aria_label("Entry details. Arrow and page keys scroll.")
            .map(|panel| {
                if stacked {
                    panel.w_full().h(rems(STACKED_DETAILS_HEIGHT)).flex_none()
                } else {
                    panel.flex_1().min_h_0()
                }
            })
            // Long values wrap inside the pane; they never widen it.
            .min_w_0()
            .flex()
            .flex_col()
            .gap_1()
            .p_1()
            .border_1()
            .border_color(border)
            .focus(move |style| style.border_color(ring))
            .track_scroll(&self.details_scroll)
            .overflow_y_scroll()
            .on_key_down(cx.listener(|app, event: &KeyDownEvent, _, cx| {
                app.details_key(&event.keystroke.key, cx)
            }));
        let Some(found) = self
            .browser
            .selected()
            .and_then(|selection| details(snapshot, selection))
        else {
            let text = "Select an entry to see its catalog metadata and relationships.";
            return panel.child(
                div()
                    .id("entity-placeholder")
                    .role(Role::Label)
                    .aria_value(text)
                    .text_sm()
                    .text_color(muted)
                    .child(text)
                    .test_support(),
            );
        };
        panel
            .child(
                div()
                    .id("entity-title")
                    .role(Role::Heading)
                    .aria_label(found.title.clone())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(found.title.clone())
                    .test_support(),
            )
            .children(found.fields.into_iter().map(|field| {
                let value = field.value.display();
                let slug = field.label.to_lowercase().replace(' ', "-");
                div()
                    .id(SharedString::from(format!("detail-{slug}")))
                    .role(Role::Label)
                    .aria_value(format!("{}: {value}", field.label))
                    .flex()
                    .flex_row()
                    .gap_3()
                    .text_sm()
                    .child(
                        div()
                            .w(rems(DETAIL_LABEL_WIDTH))
                            .flex_none()
                            .text_color(muted)
                            .child(field.label),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(field.value.is_unavailable(), |d| d.text_color(muted))
                            .child(value),
                    )
                    .test_support()
            }))
    }
}

impl Render for DesktopApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.apply_options(window, cx);
        if std::mem::take(&mut self.closing_asked) && self.closing.is_some() {
            window.focus(&self.closing_focus, cx);
        }
        // The close question went away with the focus in it: the button of
        // the surface that is shown stays, and takes it (R13.1).
        // A control of the close question that had the focus is not drawn
        // any more: the bar takes it while it is there, and the button of
        // the shown surface when it is gone (R13.1).
        let [wait, cancel, stay, now] = &self.closing_buttons;
        let choice = wait.is_focused(window) || cancel.is_focused(window);
        let now = now.is_focused(window);
        match self.closing {
            Some(_) if now && !self.can_close_now(cx) => {
                window.focus(&self.closing_focus, cx);
            }
            Some(Closing::Asked) => {}
            Some(_) if choice => window.focus(&self.closing_focus, cx),
            Some(_) => {}
            None if choice
                || now
                || stay.is_focused(window)
                || self.closing_focus.is_focused(window) =>
            {
                let shown = Surface::ALL
                    .iter()
                    .position(|surface| *surface == self.surface)
                    .unwrap_or_default();
                window.focus(&self.nav_focus[shown], cx);
            }
            None => {}
        }
        self.in_view.frame(window, cx);
        let stacked = stacked(window);
        let theme = cx.theme();
        let (background, foreground, border, accent, accent_fg, ring) = (
            theme.background,
            theme.foreground,
            theme.border,
            theme.accent,
            theme.accent_foreground,
            theme.ring,
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(background)
            .text_color(foreground)
            .child(self.context_bar(cx))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .min_h_0()
                    .child(
                        div()
                            .id("surface-nav")
                            .role(Role::Navigation)
                            .aria_label("Surfaces")
                            .w(px(NAV_WIDTH))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_2()
                            .border_r_1()
                            .border_color(border)
                            // The project's mark and short name; the window
                            // title already names the application to AT.
                            .child(
                                div()
                                    .id("brand")
                                    .flex()
                                    .flex_row()
                                    // The rail has a fixed width. At larger
                                    // text the name no longer fits beside
                                    // the mark: it moves below it and, where
                                    // it does not fit on one line there
                                    // either, wraps onto two (owner decision,
                                    // 2026-12-22) instead of painting over
                                    // the main area.
                                    .flex_wrap()
                                    .items_center()
                                    .gap_2()
                                    // No right padding: at the default text
                                    // size the name needs nearly the whole
                                    // row. It fits with about 2 px to spare
                                    // on Windows at 150%, which the native
                                    // reflow scenario checks; where it does
                                    // not fit, it moves below the mark.
                                    .pl_1()
                                    .child(
                                        // A box of its own, so that tests can
                                        // find the mark wherever the row puts
                                        // it.
                                        div()
                                            .id("brand-mark")
                                            .flex_none()
                                            .child(img(BRAND_MARK).size_5())
                                            .test_support(),
                                    )
                                    .child(
                                        div()
                                            .id("brand-name")
                                            // May shrink to the row and wrap;
                                            // whatever still does not fit is
                                            // clipped, never drawn outside.
                                            .min_w_0()
                                            .overflow_hidden()
                                            // Two words, not one text: GPUI
                                            // breaks a line before a space that
                                            // does not fit, which indents the
                                            // second line by that space.
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .gap_x_1()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            // Each word in a box of its
                                            // own that does not shrink: tests
                                            // read where each word is, and a
                                            // word wider than the row is cut
                                            // at the name's edge, not squeezed.
                                            .child(
                                                div()
                                                    .id("brand-name-first")
                                                    .flex_none()
                                                    .child("Vanguard")
                                                    .test_support(),
                                            )
                                            .child(
                                                div()
                                                    .id("brand-name-second")
                                                    .flex_none()
                                                    .child("Frontier")
                                                    .test_support(),
                                            )
                                            .test_support(),
                                    )
                                    .test_support(),
                            )
                            .children(Surface::ALL.map(|surface| {
                                let current = surface == self.surface;
                                // Kit's unstyled Button: it keeps the focus,
                                // the Tab stop and Enter/Space activation
                                // (R13.1). The name says which one is shown;
                                // the accent only repeats it (R13.3).
                                let index = Surface::ALL
                                    .iter()
                                    .position(|other| *other == surface)
                                    .unwrap_or_default();
                                BaseButton::new(surface.id())
                                    .track_focus(&self.nav_focus[index])
                                    .accessibility_label(if current {
                                        format!("{}, current surface", surface.name())
                                    } else {
                                        surface.name().to_string()
                                    })
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .border_1()
                                    .border_color(gpui_kit::transparent_black())
                                    .text_sm()
                                    .when(current, |item| item.bg(accent).text_color(accent_fg))
                                    .focus(move |style| style.border_color(ring))
                                    .child(surface.name())
                                    .on_click(cx.listener(move |app, _, _, cx| {
                                        app.show_surface(surface, cx)
                                    }))
                            }))
                            .test_support(),
                    )
                    .child(self.context_summary(stacked, cx)),
            )
    }
}

/// As [`open_desktop_with_engine`], for a host that was started with the
/// profile's journal, or without one and the reason (`engine_start`).
pub fn open_desktop_recording(
    cx: &mut App,
    options: WindowOptions,
    saved: Option<PathBuf>,
    engine: Result<(EngineClient, Option<String>), String>,
) -> Result<(AnyWindowHandle, Entity<DesktopApp>), String> {
    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| {
            let (client, unrecorded, unavailable) = match engine {
                Ok((client, unrecorded)) => (Some(client), unrecorded, None),
                Err(reason) => (None, None, Some(reason)),
            };
            let mut app = DesktopApp::with_recording_engine(saved, client, unrecorded, window, cx);
            app.watch_unavailable = unavailable;
            // A close while a validation step runs needs a choice (R9.7).
            let view = cx.weak_entity();
            window.on_window_should_close(cx, move |_, cx| {
                view.update(cx, |app, cx| app.should_close(cx))
                    .unwrap_or(true)
            });
            app
        })
    })
    .map_err(|error| format!("Cannot open the native desktop window: {error:#}"))
}

/// Kit mounts its Root around this content.
pub fn open_desktop(
    cx: &mut App,
    options: WindowOptions,
    saved: Option<PathBuf>,
) -> Result<(AnyWindowHandle, Entity<DesktopApp>), String> {
    gpui_kit::open_window(options, cx, move |window, cx| {
        cx.new(|cx| DesktopApp::new(saved, window, cx))
    })
    .map_err(|error| format!("Cannot open the native desktop window: {error:#}"))
}

/// As [`open_desktop`], with the engine host that refreshes the loaded
/// checkout automatically. `Err` carries why the host is unavailable; the
/// window then says so and Refresh stays the only way to re-read.
pub fn open_desktop_with_engine(
    cx: &mut App,
    options: WindowOptions,
    saved: Option<PathBuf>,
    engine: Result<EngineClient, String>,
) -> Result<(AnyWindowHandle, Entity<DesktopApp>), String> {
    open_desktop_recording(cx, options, saved, engine.map(|client| (client, None)))
}

/// In-crate tests for branches the integration tests cannot reach: the engine
/// lock and the list's scroll handle are private. Test-only; no production
/// seam. Headless, not native rendering or AT evidence.
#[cfg(test)]
mod tests {
    use std::path::Path;

    use gpui_kit::test::TestWindowExt as _;
    use gpui_kit::{Bounds, TestAppContext, WindowBounds, size};
    use vfa_engine::engine::validation::ValidationTarget;

    use super::*;
    use crate::jobs::Phase;

    /// Bound for every loop that ticks the scheduler.
    const STEP_BOUND: usize = 200;

    // Copied from tests/ui/context.rs: a valid checkout of the engine's
    // compatibility fixture under a path with spaces and non-ASCII text.
    fn copy_tree(source: &Path, target: &Path) {
        std::fs::create_dir_all(target).unwrap();
        for entry in std::fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let to = target.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy_tree(&entry.path(), &to);
            } else {
                std::fs::copy(entry.path(), to).unwrap();
            }
        }
    }

    fn checkout(temp: &Path, name: &str) -> PathBuf {
        let root = temp.join(name);
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../vfa-engine/tests/fixtures/compatibility/core/catalog"),
            &root.join("catalog"),
        );
        std::fs::write(
            root.join("package.json"),
            r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
        )
        .unwrap();
        root
    }

    fn open(cx: &mut TestAppContext, root: PathBuf) -> (AnyWindowHandle, Entity<DesktopApp>) {
        cx.update(gpui_kit::init);
        let opened = cx.update(|cx| {
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            open_desktop(
                cx,
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                Some(root),
            )
            .expect("the shell opens on the test platform")
        });
        cx.run_until_parked();
        assert!(cx.read(|cx| opened.1.read(cx).state.loaded().is_some()));
        opened
    }

    fn selected(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Option<String> {
        cx.read(|cx| view.read(cx).browser.selected().map(|s| s.id.clone()))
    }

    fn row_ids(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Vec<String> {
        cx.read(|cx| {
            view.read(cx)
                .browser
                .rows()
                .iter()
                .map(|row| row.id.clone())
                .collect()
        })
    }

    #[gpui_kit::test]
    fn a_refresh_on_a_poisoned_engine_keeps_the_selection_and_says_why(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let (handle, view) = open(cx, checkout(temp.path(), "poisoned"));
        view.update(cx, |app, cx| app.select_entity("Beta-agent", cx));
        assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));

        // Poison the app's own engine lock: a joined thread panics while
        // holding it. No panic hook: hooks are global to the test process.
        let engine = cx.read(|cx| Arc::clone(&view.read(cx).engine));
        let holder = Arc::clone(&engine);
        let joined = std::thread::spawn(move || {
            let _guard = holder.lock().unwrap();
            panic!("test: poison the engine lock");
        })
        .join();
        assert!(joined.is_err());
        assert!(engine.is_poisoned());

        view.update(cx, |app, cx| app.refresh(cx));
        cx.run_until_parked();
        let expected = format!(
            "Refresh failed: {}.",
            search::POISONED.trim_end_matches('.')
        );
        assert_eq!(
            expected,
            "Refresh failed: The engine stopped after an earlier failure. Restart the Desktop."
        );
        cx.read(|cx| {
            let app = view.read(cx);
            assert_eq!(app.refresh_note, Some((expected.clone(), Role::Alert)));
            assert!(!app.is_refreshing());
            assert!(app.state.loaded().is_some(), "the last data stays loaded");
            // No usable snapshot: nothing changed, so the selection is kept.
            assert_eq!(
                app.browser.selected().map(|s| s.id.as_str()),
                Some("Beta-agent")
            );
            // The search the refresh starts cannot lock the engine either.
            assert!(app.browser.is_pending());
            assert_eq!(app.notice.as_deref(), Some(search::POISONED));
            assert_eq!(app.engine_selection(), None);
        });
        let shown = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.find("refresh-note").label().map(str::to_string)
            })
            .unwrap();
        assert_eq!(shown.as_deref(), Some(expected.as_str()));
    }

    /// No step runs, and the record of an ended one is not saved: the window
    /// waits for it, and closes by itself once it is saved or at once when
    /// the operator does not want to wait.
    #[gpui_kit::test]
    fn a_close_waits_for_the_record_of_an_ended_step(cx: &mut TestAppContext) {
        cx.executor().allow_parking();
        for wait in [true, false] {
            let temp = tempfile::tempdir().unwrap();
            let (handle, view) = open(cx, checkout(temp.path(), "unsaved"));
            let jobs = cx.read(|cx| view.read(cx).jobs.clone());
            jobs.update(cx, |jobs, cx| jobs.set_kept(1, cx));
            assert!(!view.update(cx, |app, cx| app.should_close(cx)));
            let text = cx
                .update_window(handle, |_, window, cx| {
                    window.render_frame(cx);
                    assert!(window.try_find("closing-wait").is_none(), "no step runs");
                    window.find("closing-text").label().map(str::to_string)
                })
                .unwrap()
                .unwrap();
            assert!(text.contains("its record is not saved yet"), "{text}");
            jobs.update(cx, |_, cx| cx.emit(JobsEvent::Changed));
            cx.run_until_parked();
            assert!(cx.windows().contains(&handle), "still not saved");
            // The engine saves again only when asked: the window asks at
            // once and goes on asking while it waits.
            let retries = |cx: &mut TestAppContext| cx.read(|cx| jobs.read(cx).retries);
            assert_eq!(retries(cx), 1);
            cx.executor().advance_clock(RETRY_PAUSE);
            cx.run_until_parked();
            assert_eq!(retries(cx), 2);
            if wait {
                jobs.update(cx, |jobs, cx| jobs.set_kept(0, cx));
            } else {
                cx.update_window(handle, |_, window, cx| {
                    window.render_frame(cx);
                    window.click("closing-now", cx);
                })
                .unwrap();
            }
            cx.run_until_parked();
            assert!(!cx.windows().contains(&handle), "wait: {wait}");
        }
    }

    /// Lines arrive and the operator scrolls up before the next frame: the
    /// scroll wins, and the output does not jump back to its end.
    #[gpui_kit::test]
    fn a_scroll_up_wins_over_lines_that_arrived_before_it(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let (handle, view) = open(cx, checkout(temp.path(), "scrolled"));
        view.update(cx, |app, cx| app.show_surface(Surface::Validation, cx));
        let jobs = cx.read(|cx| view.read(cx).jobs.clone());
        jobs.update(cx, |jobs, cx| jobs.print(100, cx));
        cx.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            for _ in 0..60 {
                if window.find("jobs-output").focused() == Some(true) {
                    break;
                }
                window.press("tab", cx);
                window.render_frame(cx);
            }
            assert_eq!(window.find("jobs-output").focused(), Some(true));
            assert!(jobs.read(cx).scrolled().1 > 0.0, "it follows at first");
            jobs.update(cx, |jobs, cx| jobs.print(10, cx));
            window.press("home", cx);
            window.render_frame(cx);
            window.render_frame(cx);
            assert_eq!(jobs.read(cx).scrolled().1, 0.0);
            jobs.update(cx, |jobs, cx| jobs.print(10, cx));
            window.render_frame(cx);
            assert_eq!(jobs.read(cx).scrolled().1, 0.0);
            assert_eq!(jobs.read(cx).tail().newer(), 10);
        })
        .unwrap();
    }

    /// A quit waits longer than GPUI would for a host that is still stopping.
    #[test]
    fn a_quit_waits_for_a_host_that_needs_a_moment() {
        let started = Instant::now();
        let mut polls = 0;
        let slow: Stopped = Box::pin(std::future::poll_fn(move |_| {
            polls += 1;
            if started.elapsed() > gpui_kit::SHUTDOWN_TIMEOUT * 2 {
                assert!(polls > 1);
                std::task::Poll::Ready(())
            } else {
                std::task::Poll::Pending
            }
        }));
        assert!(wait_here(slow).is_none());
        assert!(started.elapsed() > gpui_kit::SHUTDOWN_TIMEOUT * 2);
    }

    /// The engine does not stop: the window stays and says so, instead of a
    /// Desktop that goes on without one.
    #[gpui_kit::test]
    fn a_window_stays_while_the_engine_does_not_stop(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let (handle, view) = open(cx, checkout(temp.path(), "stopping"));
        view.update(cx, |app, cx| app.stopping(cx));
        let text = |cx: &mut TestAppContext| {
            cx.run_until_parked();
            cx.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                assert!(window.try_find("closing-stay").is_none(), "no way back");
                window.find("closing-text").label().map(str::to_string)
            })
            .unwrap()
            .unwrap()
        };
        assert!(text(cx).starts_with("The engine was asked to stop."));
        cx.executor().advance_clock(STOP_LIMIT);
        assert!(text(cx).starts_with("The engine has not stopped"));
        // No step runs and no record waits; the host is what has not ended.
        assert!(!view.update(cx, |app, cx| app.should_close(cx)));
        view.update(cx, |app, cx| app.keep_open(cx));
        assert_eq!(
            cx.read(|cx| view.read(cx).closing()),
            Some(Closing::Stopping)
        );
    }

    /// A job that cannot look at the runs, because the engine lock is
    /// poisoned, does not make an unsaved record look saved.
    #[gpui_kit::test]
    fn a_poisoned_engine_does_not_forget_an_unsaved_record(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let (_, view) = open(cx, checkout(temp.path(), "forgotten"));
        let (engine, jobs) = cx.read(|cx| {
            let app = view.read(cx);
            (Arc::clone(&app.engine), app.jobs.clone())
        });
        let joined = std::thread::spawn(move || {
            let _guard = engine.lock().unwrap();
            panic!("test: poison the engine lock");
        })
        .join();
        assert!(joined.is_err());
        jobs.update(cx, |jobs, cx| {
            jobs.set_kept(1, cx);
            jobs.choose(ValidationTarget::Full, cx);
            assert!(jobs.is_working());
        });
        cx.run_until_parked();
        cx.read(|cx| {
            let jobs = jobs.read(cx);
            assert!(!jobs.is_working());
            assert!(
                matches!(jobs.phase(), Phase::Refused(_)),
                "{:?}",
                jobs.phase()
            );
        });
        assert!(!view.update(cx, |app, cx| app.should_close(cx)));
    }

    /// A running step whose end cannot be taken up any more, because the
    /// engine lock is poisoned: the window can still be closed, and only
    /// then without the step's end.
    #[gpui_kit::test]
    fn a_window_closes_although_the_engine_never_answers(cx: &mut TestAppContext) {
        fn until(cx: &mut TestAppContext, what: &str, done: impl Fn(&App) -> bool) {
            for _ in 0..12_000 {
                cx.run_until_parked();
                if cx.read(&done) {
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
                cx.executor().advance_clock(Duration::from_millis(16));
            }
            panic!("{what} within 60 s");
        }
        cx.executor().allow_parking();
        cx.update(gpui_kit::init);
        let temp = tempfile::tempdir().unwrap();
        let root = checkout(temp.path(), "unanswered");
        for (file, text) in [
            (
                "package.json",
                r#"{"name":"@raishin/vanguard-frontier-agentic",
                    "scripts":{"validate":"node slow.mjs"}}"#,
            ),
            ("package-lock.json", "{}"),
            ("slow.mjs", "setInterval(() => {}, 1000);\n"),
        ] {
            std::fs::write(root.join(file), text).unwrap();
        }
        let start = crate::engine_start::start_engine(Some(&temp.path().join("profile"))).unwrap();
        let engine = Ok((start.client.clone(), start.unrecorded.clone()));
        let (handle, view) = cx.update(|cx| {
            let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            open_desktop_recording(cx, options, Some(root), engine).unwrap()
        });
        let jobs = cx.read(|cx| view.read(cx).jobs.clone());
        until(cx, "ready", |cx| {
            view.read(cx).state.loaded().is_some()
                && jobs.read(cx).recording().ready
                && !view.read(cx).session_busy()
        });
        view.update(cx, |app, cx| app.show_surface(Surface::Validation, cx));
        until(cx, "listed", |cx| !jobs.read(cx).is_working());
        jobs.update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
        until(cx, "asked", |cx| {
            matches!(jobs.read(cx).phase(), Phase::Question(_)) && !jobs.read(cx).is_working()
        });
        jobs.update(cx, |jobs, cx| jobs.trust(cx));
        until(cx, "trusted", |cx| {
            *jobs.read(cx).phase() == Phase::Trusted && !jobs.read(cx).is_working()
        });
        jobs.update(cx, |jobs, cx| jobs.run(cx));
        until(cx, "running", |cx| {
            jobs.read(cx).running_operation().is_some() && !jobs.read(cx).is_working()
        });
        assert!(!view.update(cx, |app, cx| app.should_close(cx)));
        let offered = |cx: &mut TestAppContext| {
            cx.update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.try_find("closing-now").is_some()
            })
            .unwrap()
        };
        assert!(!offered(cx), "the engine still answers");
        view.update(cx, |app, cx| app.close_now(cx));
        cx.run_until_parked();
        assert!(cx.windows().contains(&handle), "not without that reason");

        let engine = cx.read(|cx| Arc::clone(&view.read(cx).engine));
        let holder = Arc::clone(&engine);
        let joined = std::thread::spawn(move || {
            let _guard = holder.lock().unwrap();
            panic!("test: poison the engine lock");
        })
        .join();
        assert!(joined.is_err());
        view.update(cx, |app, cx| app.close_after_step(true, cx));
        until(cx, "unanswered", |cx| jobs.read(cx).is_unanswered());
        assert!(cx.windows().contains(&handle), "the operator decides");
        assert!(offered(cx));
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("closing-now", cx);
        })
        .unwrap();
        until(cx, "closed", |cx| !cx.windows().contains(&handle));
        // The host was asked to stop, and does.
        let host = start.host;
        std::thread::spawn(move || host.join().unwrap())
            .join()
            .unwrap();
    }

    /// A change observed after the engine lock was poisoned: one alert, the
    /// selection kept, and automatic refresh off for good. No engine host:
    /// the observations are handed to `source_changed` directly.
    #[gpui_kit::test]
    fn a_poisoned_engine_stops_automatic_refresh_with_one_alert(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let (handle, view) = open(cx, checkout(temp.path(), "poisoned watch"));
        view.update(cx, |app, cx| app.select_entity("Beta-agent", cx));
        let context = cx.read(|cx| view.read(cx).state.loaded().unwrap().context().clone());
        let armed = |sequence| SourceWatchState {
            context: Some(context.clone()),
            sequence,
            status: SourceWatchStatus::Armed,
        };
        let engine = cx.read(|cx| Arc::clone(&view.read(cx).engine));
        let holder = Arc::clone(&engine);
        let joined = std::thread::spawn(move || {
            let _guard = holder.lock().unwrap();
            panic!("test: poison the engine lock");
        })
        .join();
        assert!(joined.is_err());

        view.update(cx, |app, cx| app.source_changed(armed(1), cx));
        assert!(cx.read(|cx| view.read(cx).is_refreshing()));
        cx.run_until_parked();
        let alert = "Automatic refresh failed: The engine stopped after an earlier failure. \
                     Restart the Desktop.";
        cx.read(|cx| {
            let app = view.read(cx);
            assert_eq!(app.refresh_note, Some((alert.to_string(), Role::Alert)));
            assert!(app.watch_disabled);
            assert!(!app.is_refreshing());
            assert!(app.state.loaded().is_some(), "the last data stays loaded");
            assert_eq!(
                app.browser.selected().map(|s| s.id.as_str()),
                Some("Beta-agent")
            );
        });
        let line = cx
            .update_window(handle, |_, window, cx| {
                window.render_frame(cx);
                window.find("auto-refresh").label().map(str::to_string)
            })
            .unwrap();
        assert_eq!(
            line.as_deref(),
            Some(
                "Automatic refresh: off. The engine stopped after an earlier failure. \
                 Restart the Desktop."
            )
        );

        // Later changes start nothing and repeat nothing.
        view.update(cx, |app, cx| {
            app.refresh_note = None;
            app.source_changed(armed(2), cx);
            assert!(!app.is_refreshing());
            assert!(!app.is_change_pending());
        });
        cx.run_until_parked();
        assert_eq!(cx.read(|cx| view.read(cx).refresh_note.clone()), None);
    }

    #[gpui_kit::test]
    fn arrow_keys_do_not_scroll_while_the_engine_refuses_the_move(cx: &mut TestAppContext) {
        let temp = tempfile::tempdir().unwrap();
        let (handle, view) = open(cx, checkout(temp.path(), "arrows"));
        let all = row_ids(cx, &view);
        assert_eq!(all, ["alpha-agent", "Beta-agent", "zeta-agent"]);
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            window.click("catalog-search", cx);
            window.input("zeta", cx);
        })
        .unwrap();
        // Doc-hidden gpui test API (TestAppContext::dispatcher,
        // TestDispatcher::tick): run only the search workers. The engine now
        // shows ["zeta-agent"] while the list still shows every agent.
        for step in 0..=STEP_BOUND {
            assert!(step < STEP_BOUND, "background work did not drain");
            if !cx.dispatcher.tick(true) {
                break;
            }
        }
        assert!(cx.read(|cx| view.read(cx).browser.is_pending()));
        assert_eq!(row_ids(cx, &view), all);

        // "down" from no selection moves to alpha-agent, which the engine's
        // result does not hold: it refuses, and the list must not scroll.
        let deferred = view.update(cx, |app, cx| {
            app.list_key("down", cx);
            app.list_scroll.0.borrow().deferred_scroll_to_item
        });
        assert!(deferred.is_none(), "scrolled to {deferred:?}");
        assert_eq!(selected(cx, &view), None);

        // Positive control: once settled, the same keys select and scroll.
        cx.run_until_parked();
        assert_eq!(row_ids(cx, &view), ["zeta-agent"]);
        view.update(cx, |app, cx| {
            app.filters.text.clear();
            app.start_search(cx);
        });
        cx.run_until_parked();
        assert_eq!(row_ids(cx, &view), all);
        let deferred = view.update(cx, |app, cx| {
            app.list_key("end", cx);
            app.list_scroll.0.borrow().deferred_scroll_to_item
        });
        assert_eq!(deferred.map(|d| d.item_index), Some(all.len() - 1));
        assert_eq!(selected(cx, &view).as_deref(), Some("zeta-agent"));
    }
}
