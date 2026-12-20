//! Native shell: a context bar with the explicit checkout picker, a surface
//! sidebar and the loaded context. Owner direction (design/product-context.md):
//! Kit defaults with Kit's theme primary as the one accent, compact density,
//! plain factual text, top context bar and left sidebar.
//!
//! The engine's `SourceSession` owns identity, validation and the operation
//! guard. Loading runs on GPUI's background executor, never on the UI thread,
//! and only one load runs at a time, so the session never ends up holding a
//! context other than the one the operator asked for last.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::theme::ActiveTheme as _;
use gpui_kit::component::{Disableable as _, Sizable as _};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, PathPromptOptions, Render, SharedString, StatefulInteractiveElement as _,
    Styled as _, Subscription, Task, TestSupportExt as _, Window, WindowOptions, div, px,
};
use vfa_engine::engine::session::{OperationId, SessionError, SourceSession};
use vfa_engine::engine::snapshot::CatalogSnapshot;
use vfa_engine::persistence::operations::OperationStatus;

use crate::checkout_picker::{
    COLLECTIONS, PickerState, context_status, failure_text, is_nonterminal,
};

const LOCKED_TEXT: &str = "Source changes are locked until every running operation finishes.";
const BUSY_LOADING: &str = "A checkout is still loading. Wait for it to finish, then choose again.";

pub struct DesktopApp {
    session: Arc<Mutex<SourceSession>>,
    state: PickerState,
    notice: Option<SharedString>,
    path_input: Entity<InputState>,
    nonterminal: Vec<OperationId>,
    _load: Option<Task<()>>,
    _prompt: Option<Task<()>>,
    _input_events: Subscription,
}

impl DesktopApp {
    /// `saved` is validated exactly as a fresh selection is; an invalid one
    /// shows UNAVAILABLE with the picker, never a fallback to the launch folder.
    pub fn new(saved: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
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
        let mut app = Self {
            session: Arc::new(Mutex::new(SourceSession::new())),
            state: PickerState::NotConfigured,
            notice: None,
            path_input,
            nonterminal: Vec::new(),
            _load: None,
            _prompt: None,
            _input_events: input_events,
        };
        if let Some(path) = saved {
            app.load(path, cx);
        }
        app
    }

    pub fn state(&self) -> &PickerState {
        &self.state
    }

    pub fn is_locked(&self) -> bool {
        !self.nonterminal.is_empty()
    }

    fn controls_disabled(&self) -> bool {
        self.is_locked() || self.state.is_loading()
    }

    /// Start one load of an explicit path. Refused while locked or loading.
    pub fn load(&mut self, path: PathBuf, cx: &mut Context<Self>) {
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
        self.notice = None;
        let previous = self.state.loaded().cloned();
        self.state = PickerState::Loading {
            path: path.clone(),
            previous,
        };
        let session = Arc::clone(&self.session);
        let target = path.clone();
        let work = cx.background_executor().spawn(async move {
            match session.lock() {
                Ok(mut session) => session.select(&target),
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
        self.state = match result {
            Ok(snapshot) => PickerState::Loaded(snapshot),
            Err(SessionError::Busy) => {
                self.notice = Some(LOCKED_TEXT.into());
                match previous {
                    Some(snapshot) => PickerState::Loaded(snapshot),
                    None => PickerState::NotConfigured,
                }
            }
            Err(error) => PickerState::Unavailable {
                reason: failure_text(&path, &error),
                path,
                previous,
            },
        };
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
        if self.state.is_loading() {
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
        if self.state.is_loading() {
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

    // Never reached while a load holds the lock: callers refuse during Loading.
    fn with_session<R>(
        &self,
        f: impl FnOnce(&mut SourceSession) -> Result<R, SessionError>,
    ) -> Result<R, SessionError> {
        let mut session = self.session.lock().map_err(|_| SessionError::NoSource)?;
        f(&mut session)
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
                            .aria_label(path_label)
                            .flex_1()
                            .text_sm()
                            .child(path_text)
                            .test_support(),
                    )
                    .child(
                        div()
                            .id("checkout-status")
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
                    .gap_2()
                    .child(
                        div().flex_1().child(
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
                            .disabled(disabled)
                            .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
                    ),
            )
    }

    fn notice_text(&self) -> Option<String> {
        if self.is_locked() {
            return Some(LOCKED_TEXT.to_string());
        }
        if let Some(notice) = &self.notice {
            return Some(notice.to_string());
        }
        match &self.state {
            PickerState::NotConfigured => {
                Some("No checkout selected. Choose a folder to load its catalog.".into())
            }
            PickerState::Loading { path, .. } => Some(format!("Loading {}.", path.display())),
            PickerState::Unavailable {
                reason, previous, ..
            } => Some(match previous {
                Some(kept) => format!(
                    "UNAVAILABLE: {reason} Choose another folder. {} stays loaded.",
                    kept.context().source().root().display()
                ),
                None => format!("UNAVAILABLE: {reason} Choose another folder or correct the path."),
            }),
            PickerState::Loaded(_) => None,
        }
    }

    fn context_summary(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let mut main = div()
            .id("context-main")
            .flex_1()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .overflow_y_scroll();
        if let Some(text) = self.notice_text() {
            main = main.child(
                div()
                    .id("checkout-notice")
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
                        .aria_label(format!(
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
                .children(COLLECTIONS.iter().map(|(kind, key, name)| {
                    let state = snapshot.collection(*kind);
                    let word = crate::checkout_picker::DataStatus::from(state.status).word();
                    div()
                        .id(SharedString::from(format!("collection-{key}")))
                        .aria_label(format!("{name}: {}, {word}", state.count))
                        .flex()
                        .flex_row()
                        .gap_3()
                        .text_sm()
                        .child(div().w(px(140.)).child(*name))
                        .child(div().w(px(48.)).child(state.count.to_string()))
                        .child(word)
                        .test_support()
                }));
        }
        main
    }
}

impl Render for DesktopApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (background, foreground, border, accent, accent_fg) = (
            theme.background,
            theme.foreground,
            theme.border,
            theme.accent,
            theme.accent_foreground,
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
                            .aria_label("Surfaces")
                            .w(px(168.))
                            .flex()
                            .flex_col()
                            .p_2()
                            .border_r_1()
                            .border_color(border)
                            .child(
                                div()
                                    .id("nav-catalog")
                                    .aria_label("Catalog, current surface")
                                    .px_2()
                                    .py_1()
                                    .rounded_sm()
                                    .bg(accent)
                                    .text_color(accent_fg)
                                    .text_sm()
                                    .child("Catalog")
                                    .test_support(),
                            )
                            .test_support(),
                    )
                    .child(self.context_summary(cx)),
            )
    }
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
