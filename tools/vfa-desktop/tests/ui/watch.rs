//! Automatic refresh from the engine host's source watch, through Kit's
//! in-process harness over real engine loads and refreshes of temporary
//! checkouts. Most tests hand the host's observations straight to
//! `DesktopApp::source_changed`, built from the loaded context, so every
//! interleaving is staged deterministically; the rest run a real
//! `EngineHost` in-process with bounded waits. Headless, not native
//! rendering, file-notification or AT evidence.

use std::future::Future as _;
use std::path::Path;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

use gpui_kit::component::theme::Theme;
use gpui_kit::test::{TestEventExt as _, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, InputEvent as _, Pixels, Role, ScrollDelta,
    ScrollEvent, TestAppContext, Window, WindowBounds, WindowOptions, point, px, size,
};
use vfa_desktop::app::{DesktopApp, open_desktop_with_engine};
use vfa_desktop::catalog::search::{self, Engine, Reload};
use vfa_desktop::checkout_picker::PickerState;
use vfa_engine::engine::catalog::{CatalogController, SearchQuery};
use vfa_engine::engine::contracts::{ShutdownChoice, SourceWatchState, SourceWatchStatus};
use vfa_engine::engine::runtime::{EngineClient, EngineHost};
use vfa_engine::engine::session::{ContextTag, SourceSession};
use vfa_engine::engine::snapshot::{CatalogSnapshot, CollectionKind};

use super::catalog::{click, edit_json, loaded, text_of};
use super::context::{checkout, look};

/// Bound for every loop that ticks the scheduler.
const STEP_BOUND: usize = 200;
const ON: &str = "Automatic refresh: on";
const CHANGED: &str = "Refreshed automatically: the catalog changed.";

fn loaded_context(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> ContextTag {
    cx.read(|cx| {
        view.read(cx)
            .state()
            .loaded()
            .expect("a loaded context")
            .context()
            .clone()
    })
}

fn observed(context: &ContextTag, sequence: u64, status: SourceWatchStatus) -> SourceWatchState {
    SourceWatchState {
        context: Some(context.clone()),
        sequence,
        status,
    }
}

fn armed(context: &ContextTag, sequence: u64) -> SourceWatchState {
    observed(context, sequence, SourceWatchStatus::Armed)
}

/// Hand the Desktop one observation of the host's watch, as the feed does.
fn send(cx: &mut TestAppContext, view: &Entity<DesktopApp>, state: SourceWatchState) {
    view.update(cx, |app, cx| app.source_changed(state, cx));
}

fn refreshing(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> bool {
    cx.read(|cx| view.read(cx).is_refreshing())
}

fn pending(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> bool {
    cx.read(|cx| view.read(cx).is_change_pending())
}

fn loading(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> bool {
    cx.read(|cx| view.read(cx).state().is_loading())
}

fn snapshot(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Arc<CatalogSnapshot> {
    cx.read(|cx| view.read(cx).state().loaded().cloned().expect("loaded"))
}

fn shown_ids(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Vec<String> {
    cx.read(|cx| {
        view.read(cx)
            .browser()
            .rows()
            .iter()
            .map(|row| row.id.clone())
            .collect()
    })
}

fn selected(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Option<String> {
    cx.read(|cx| view.read(cx).browser().selected().map(|s| s.id.clone()))
}

/// The refresh note's text and role, if one is shown.
fn note(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Option<(String, Option<Role>)> {
    look(cx, handle, |window, _| {
        window
            .try_find("refresh-note")
            .map(|note| (note.label().unwrap_or_default().to_string(), note.role()))
    })
}

fn note_text(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Option<String> {
    note(cx, handle).map(|(text, _)| text)
}

/// The automatic-refresh line's accessible text and role.
fn auto_refresh(cx: &mut TestAppContext, handle: AnyWindowHandle) -> (String, Option<Role>) {
    look(cx, handle, |window, _| {
        let line = window.find("auto-refresh");
        (line.label().unwrap_or_default().to_string(), line.role())
    })
}

fn agents() -> SearchQuery {
    SearchQuery {
        collection: CollectionKind::Agents,
        text: String::new(),
        provider: None,
        harness: None,
    }
}

/// What the engine itself returns for this checkout, from an independent
/// session: the oracle, as in search.rs.
fn engine_ids(root: &Path, query: SearchQuery) -> Vec<String> {
    let mut session = SourceSession::new();
    session
        .select(&std::fs::canonicalize(root).unwrap())
        .expect("fixture loads");
    let mut controller = CatalogController::new();
    let response = controller.request(&session, query).unwrap().execute();
    assert!(controller.accept(&session, response));
    controller
        .visible(&session)
        .unwrap()
        .entities()
        .iter()
        .map(|e| e.id.clone())
        .collect()
}

fn add_agent(root: &Path, id: &str, name: &str) {
    edit_json(root, "agents.json", |agents| {
        let mut extra = agents[0].clone();
        extra["id"] = id.into();
        extra["name"] = name.into();
        agents.as_array_mut().unwrap().push(extra);
    });
}

/// Run queued background work only, until none is left (as in search.rs):
/// `TestDispatcher::tick(true)` is doc-hidden gpui test API.
fn drain_background(cx: &mut TestAppContext) {
    for _ in 0..STEP_BOUND {
        if !cx.dispatcher.tick(true) {
            let (_, background) = cx.dispatcher.scheduler().pending_task_counts();
            assert_eq!(background, 0, "no background work is left");
            return;
        }
    }
    panic!("background work did not drain within {STEP_BOUND} steps");
}

/// Step one task at a time until `busy` is false.
fn step_until(cx: &mut TestAppContext, what: &str, busy: impl Fn(&mut TestAppContext) -> bool) {
    for step in 0..STEP_BOUND {
        if !busy(cx) {
            return;
        }
        assert!(cx.executor().tick(), "step {step}: {what} stopped early");
    }
    panic!("{what} did not finish within {STEP_BOUND} steps");
}

#[gpui_kit::test]
fn a_change_refreshes_the_checkout_and_says_it_refreshed_automatically(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "changed");
    let (handle, view) = loaded(cx, root.clone());
    click(cx, handle, "row-agents-Beta-agent");
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    assert_eq!(note(cx, handle), None);
    let before = snapshot(cx, &view);
    let context = loaded_context(cx, &view);

    add_agent(&root, "delta-agent", "Delta");
    send(cx, &view, armed(&context, 1));
    assert!(refreshing(cx, &view), "the observation alone started it");
    cx.run_until_parked();

    let after = snapshot(cx, &view);
    assert!(!refreshing(cx, &view));
    assert_ne!(after.revision(), before.revision(), "a new revision (R4.1)");
    assert_eq!(after.context(), &context, "the same context, refreshed");
    assert_eq!(shown_ids(cx, &view), engine_ids(&root, agents()));
    assert!(shown_ids(cx, &view).contains(&"delta-agent".to_string()));
    assert_eq!(selected(cx, &view).as_deref(), Some("Beta-agent"));
    assert_eq!(
        note(cx, handle),
        Some((CHANGED.to_string(), Some(Role::Status)))
    );

    // An observation already acted on, or an older one, starts nothing.
    for sequence in [1, 0] {
        send(cx, &view, armed(&context, sequence));
        assert!(!refreshing(cx, &view), "sequence {sequence} was acted on");
    }
    // Arming and Failed are not changes, whatever their sequence.
    send(cx, &view, observed(&context, 7, SourceWatchStatus::Arming));
    send(
        cx,
        &view,
        observed(&context, 8, SourceWatchStatus::Failed("x".into())),
    );
    assert!(!refreshing(cx, &view));
}

#[gpui_kit::test]
fn unchanged_bytes_keep_the_generation_and_a_broken_file_shows_stale(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "unchanged");
    let (handle, view) = loaded(cx, root.clone());
    click(cx, handle, "refresh-catalog");
    cx.run_until_parked();
    assert_eq!(
        note_text(cx, handle).as_deref(),
        Some("Refreshed: no changes.")
    );
    let before = snapshot(cx, &view);
    let context = loaded_context(cx, &view);

    // The same bytes written again: a watcher reports the write, and the
    // engine keeps the published generation (R4.4).
    let agents = root.join("catalog/agents.json");
    std::fs::write(&agents, std::fs::read(&agents).unwrap()).unwrap();
    send(cx, &view, armed(&context, 1));
    assert!(refreshing(cx, &view), "an automatic refresh ran");
    cx.run_until_parked();
    assert!(
        Arc::ptr_eq(&before, &snapshot(cx, &view)),
        "same generation"
    );
    assert_eq!(
        note_text(cx, handle).as_deref(),
        Some("Refreshed: no changes."),
        "an unchanged automatic refresh adds no note"
    );

    // A file broken after a good load: STALE with its last records, never
    // current-empty (R4.2, R4.3), with no click.
    std::fs::write(root.join("catalog/skills.json"), b"not json").unwrap();
    send(cx, &view, armed(&context, 2));
    cx.run_until_parked();
    assert_eq!(text_of(cx, handle, "collection-skills"), "Skills: 1, STALE");
    assert!(text_of(cx, handle, "catalog-problems").contains("skills.json"));
    assert_eq!(
        note(cx, handle),
        Some((
            "Refreshed automatically, but not all catalog data is current: see the problems \
             listed."
                .to_string(),
            Some(Role::Status)
        ))
    );
}

#[gpui_kit::test]
fn a_change_during_a_manual_refresh_causes_exactly_one_follow_up(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "follow-up");
    let (handle, view) = loaded(cx, root.clone());
    let context = loaded_context(cx, &view);
    click(cx, handle, "refresh-catalog");
    assert!(refreshing(cx, &view));
    // The manual refresh's worker has read the old bytes; the UI task that
    // finishes it is still queued.
    drain_background(cx);
    add_agent(&root, "delta-agent", "Delta");
    send(cx, &view, armed(&context, 1));
    assert!(pending(cx, &view), "held while the refresh runs");
    assert!(refreshing(cx, &view));
    // A second change before it finishes coalesces into the same one.
    send(cx, &view, armed(&context, 2));
    assert!(pending(cx, &view));

    let (mut follow_up, mut done) = (false, false);
    for step in 0..STEP_BOUND {
        let busy = refreshing(cx, &view);
        match note_text(cx, handle).as_deref() {
            // The manual refresh finished; the follow-up holds the engine.
            Some("Refreshed: no changes.") if busy => follow_up = true,
            Some(CHANGED) => {
                done = true;
                assert!(!busy, "step {step}: a second follow-up started");
            }
            _ => {}
        }
        if !cx.executor().tick() {
            break;
        }
    }
    cx.run_until_parked();
    assert!(follow_up, "the follow-up ran after the manual refresh");
    assert!(done, "the follow-up applied the change");
    assert!(!pending(cx, &view));
    assert!(!refreshing(cx, &view));
    assert_eq!(note_text(cx, handle).as_deref(), Some(CHANGED));
    assert_eq!(shown_ids(cx, &view), engine_ids(&root, agents()));
    assert!(shown_ids(cx, &view).contains(&"delta-agent".to_string()));
    send(cx, &view, armed(&context, 2));
    assert!(
        !refreshing(cx, &view),
        "the coalesced sequence was acted on"
    );
}

#[gpui_kit::test]
fn a_change_during_a_successful_load_of_another_checkout_is_dropped(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let first = checkout(temp.path(), "first");
    let second = checkout(temp.path(), "second");
    let (_, view) = loaded(cx, first.clone());
    let kept = loaded_context(cx, &view);
    add_agent(&first, "delta-agent", "Delta");
    view.update(cx, |app, cx| app.load(second.clone(), cx));
    assert!(loading(cx, &view));
    send(cx, &view, armed(&kept, 1));
    assert!(pending(cx, &view), "held while the load runs");
    assert!(!refreshing(cx, &view));

    step_until(cx, "the load", |cx| loading(cx, &view));
    assert!(
        !refreshing(cx, &view),
        "the replaced context is not refreshed"
    );
    assert!(!pending(cx, &view));
    cx.run_until_parked();
    assert!(!refreshing(cx, &view));
    let loaded_second = loaded_context(cx, &view);
    assert_eq!(
        loaded_second.source().root(),
        std::fs::canonicalize(&second).unwrap()
    );
    // The replaced context's observations change nothing now; the new
    // context's first one refreshes it.
    send(cx, &view, armed(&kept, 2));
    assert!(!refreshing(cx, &view));
    send(cx, &view, armed(&loaded_second, 1));
    assert!(refreshing(cx, &view));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn a_change_during_a_failed_load_is_replayed_on_the_kept_checkout(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let first = checkout(temp.path(), "kept");
    let (handle, view) = loaded(cx, first.clone());
    let kept = loaded_context(cx, &view);
    let before = snapshot(cx, &view).revision();
    add_agent(&first, "delta-agent", "Delta");
    let missing = temp.path().join("missing");
    view.update(cx, |app, cx| app.load(missing.clone(), cx));
    send(cx, &view, armed(&kept, 1));
    assert!(pending(cx, &view));

    step_until(cx, "the load", |cx| loading(cx, &view));
    assert!(refreshing(cx, &view), "the held change is replayed");
    assert!(!pending(cx, &view));
    cx.run_until_parked();
    assert!(!refreshing(cx, &view));
    let state = cx.read(|cx| view.read(cx).state().clone());
    let PickerState::Unavailable {
        path,
        reason,
        previous: Some(previous),
    } = state
    else {
        panic!("the failed switch stays UNAVAILABLE with the kept data: {state:?}");
    };
    assert_eq!(path, missing, "the failed path stays");
    assert!(!reason.is_empty());
    assert_eq!(previous.context(), &kept, "the kept context, same epoch");
    assert_ne!(previous.revision(), before, "the kept data is the new one");
    let notice = text_of(cx, handle, "checkout-notice");
    assert!(notice.starts_with("UNAVAILABLE: "), "{notice}");
    assert!(notice.contains(&reason), "{notice}");
    assert!(notice.ends_with("stays loaded."), "{notice}");
    assert_eq!(shown_ids(cx, &view), engine_ids(&first, agents()));
    assert!(shown_ids(cx, &view).contains(&"delta-agent".to_string()));
    assert_eq!(note_text(cx, handle).as_deref(), Some(CHANGED));
}

#[gpui_kit::test]
fn a_change_while_an_operation_runs_refreshes_in_place(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "locked");
    let (handle, view) = loaded(cx, root.clone());
    view.update(cx, |app, cx| app.register_operation(cx).unwrap());
    let context = loaded_context(cx, &view);
    add_agent(&root, "delta-agent", "Delta");
    send(cx, &view, armed(&context, 1));
    assert!(refreshing(cx, &view));
    cx.run_until_parked();
    // The epoch does not change, so the lock (R1.6) still holds and says so.
    assert_eq!(loaded_context(cx, &view), context);
    assert!(shown_ids(cx, &view).contains(&"delta-agent".to_string()));
    assert_eq!(
        text_of(cx, handle, "checkout-notice"),
        "Source changes are locked until every running operation finishes."
    );
    assert_eq!(note_text(cx, handle).as_deref(), Some(CHANGED));
}

#[gpui_kit::test]
fn observations_for_another_or_an_older_context_start_nothing(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let first = checkout(temp.path(), "first");
    let second = checkout(temp.path(), "second");
    let (handle, view) = loaded(cx, first.clone());
    let old_first = loaded_context(cx, &view);
    view.update(cx, |app, cx| app.load(second.clone(), cx));
    cx.run_until_parked();
    let second_context = loaded_context(cx, &view);
    assert_ne!(old_first, second_context);

    // Another context's change, with a high sequence, starts nothing...
    send(cx, &view, armed(&old_first, 50));
    assert!(!refreshing(cx, &view), "another context's change");
    // ...and consumes nothing: the loaded context's lower sequence still runs.
    send(cx, &view, armed(&second_context, 10));
    assert!(refreshing(cx, &view), "the loaded context's change");
    cx.run_until_parked();

    // Re-selecting the first checkout gives it a new epoch; its old tag is
    // another context.
    view.update(cx, |app, cx| app.load(first.clone(), cx));
    cx.run_until_parked();
    let new_first = loaded_context(cx, &view);
    assert_eq!(new_first.source(), old_first.source());
    assert_ne!(new_first, old_first, "a new epoch");
    send(cx, &view, armed(&old_first, 100));
    assert!(!refreshing(cx, &view), "the old epoch's change");
    send(cx, &view, armed(&new_first, 5));
    assert!(refreshing(cx, &view));
    cx.run_until_parked();
    // Unchanged checkouts: the automatic refreshes added no note.
    assert_eq!(note(cx, handle), None);
}

/// The reload path itself, without the UI's check: an external change for
/// an older generation is skipped by the engine and changes nothing.
#[test]
fn an_external_refresh_for_an_older_generation_is_skipped() {
    let temp = tempfile::tempdir().unwrap();
    let first = std::fs::canonicalize(checkout(temp.path(), "first")).unwrap();
    let second = std::fs::canonicalize(checkout(temp.path(), "second")).unwrap();
    let mut engine = Engine::default();
    let old = engine.session.select(&first).unwrap().context().clone();
    let current = engine.session.select(&second).unwrap();
    let engine = Mutex::new(engine);

    add_agent(&second, "delta-agent", "Delta");
    let refreshed = search::refresh(&engine, Reload::External(old.clone()));
    assert!(refreshed.skipped);
    assert!(!refreshed.changed);
    assert_eq!(refreshed.error, None);
    assert_eq!(refreshed.reload, Reload::External(old));
    let kept = refreshed.snapshot.expect("the current snapshot");
    assert!(Arc::ptr_eq(&kept, &current), "nothing re-observed");

    // Positive control: the current context's change is re-observed.
    let refreshed = search::refresh(&engine, Reload::External(current.context().clone()));
    assert!(!refreshed.skipped);
    assert!(refreshed.changed);
    assert_ne!(refreshed.snapshot.unwrap().revision(), current.revision());
}

/// A search queued, a manual refresh queued and a change observed during
/// it, with no drain between: the seeded scheduler samples the orders.
/// Reproducible seeds (`SEED`, `ITERATIONS`); a sample, not every native
/// interleaving.
#[gpui_kit::test(iterations = 16)]
fn a_search_a_refresh_and_a_change_racing_never_show_stale_rows(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "race");
    add_agent(&root, "gamma-agent", "Gamma Identity");
    let (handle, view) = loaded(cx, root.clone());
    let context = loaded_context(cx, &view);
    let gamma = SearchQuery {
        text: "gamma".into(),
        ..agents()
    };
    let before = engine_ids(&root, gamma.clone());
    add_agent(&root, "gamma-two", "Gamma Two");
    let after = engine_ids(&root, gamma.clone());
    assert_ne!(before, after, "the change alters the result");
    look(cx, handle, |window, cx| {
        window.click("catalog-search", cx);
        window.input("gamma", cx);
    });
    view.update(cx, |app, cx| app.refresh(cx));
    send(cx, &view, armed(&context, 1));
    assert!(pending(cx, &view));
    for step in 0..STEP_BOUND {
        if !cx.read(|cx| view.read(cx).browser().is_pending()) {
            assert!(
                !refreshing(cx, &view),
                "step {step}: applied while refreshing"
            );
            assert_eq!(shown_ids(cx, &view), after, "step {step}: stale rows");
        }
        if !cx.executor().tick() {
            break;
        }
    }
    cx.run_until_parked();
    assert!(!pending(cx, &view));
    assert!(!refreshing(cx, &view));
    assert_eq!(shown_ids(cx, &view), after);
}

// The automatic-refresh line, as text and as layout.

/// One wheel step over `context-main`'s left padding (as scale.rs does),
/// so the wheel reaches `context-main` and no nested scroll container.
pub(super) fn wheel_main(window: &mut Window, delta: f32, cx: &mut gpui_kit::App) {
    let main = main_region(window);
    let content = window.find("context-identity").bounds();
    let position = point(
        main.origin.x + (content.origin.x - main.origin.x) / 2.,
        main.origin.y + main.size.height / 2.,
    );
    window.pointer_move(position, None, cx);
    window.dispatch_event(
        ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(delta))),
            modifiers: window.modifiers(),
            ..Default::default()
        }
        .to_platform_input(),
        cx,
    );
    window.render_frame(cx);
}

/// The viewport right of and below the navigation: `context-main`'s region.
pub(super) fn main_region(window: &Window) -> Bounds<Pixels> {
    let viewport = window.viewport_size();
    let nav = window.find("surface-nav").bounds();
    let left = nav.origin.x + nav.size.width;
    Bounds::new(
        point(left, nav.origin.y),
        size(viewport.width - left, viewport.height - nav.origin.y),
    )
}

fn wholly_inside(window: &Window) -> bool {
    let line = window.find("auto-refresh");
    let (outer, inner, edge) = (main_region(window), line.bounds(), px(0.5));
    line.visible()
        && inner.size.width > px(0.)
        && inner.size.height > px(0.)
        && inner.origin.x >= outer.origin.x - edge
        && inner.origin.y >= outer.origin.y - edge
        && inner.origin.x + inner.size.width <= outer.origin.x + outer.size.width + edge
        && inner.origin.y + inner.size.height <= outer.origin.y + outer.size.height + edge
}

/// Brings the line wholly into view by wheel-scrolling `context-main`.
fn reach_line(cx: &mut TestAppContext, handle: AnyWindowHandle) -> Result<(), String> {
    look(cx, handle, |window, cx| {
        for _ in 0..60 {
            window.render_frame(cx);
            if wholly_inside(window) {
                return Ok(());
            }
            let (main, line) = (main_region(window), window.find("auto-refresh").bounds());
            let below = line.origin.y + line.size.height - (main.origin.y + main.size.height);
            let delta = if below > px(0.) {
                -(below / px(1.)).max(40.)
            } else {
                ((main.origin.y - line.origin.y) / px(1.)).max(40.)
            };
            wheel_main(window, delta, cx);
            if window.find("auto-refresh").bounds().origin == line.origin {
                return Err(format!("scrolling did not move it: {line:?} in {main:?}"));
            }
        }
        Err("not reachable within 60 wheel steps".into())
    })
}

#[gpui_kit::test]
fn the_line_is_inert_status_text_reachable_at_every_size(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let (handle, view) = loaded(cx, checkout(temp.path(), "line"));
    assert_eq!(
        auto_refresh(cx, handle),
        (
            "Automatic refresh: unavailable. Use Refresh.".to_string(),
            Some(Role::Status)
        ),
        "no engine host: unavailable"
    );
    // The scale.rs sweep's grid: every window at least 25 rems tall.
    let mut missed = Vec::new();
    for rem in [16., 24., 32.] {
        cx.update(|cx| {
            Theme::global_mut(cx).font_size = px(rem);
            cx.refresh_windows();
        });
        for height in [400., 480., 500., 600., 640., 800.] {
            if height < rem * 25. {
                continue;
            }
            for width in [600., 700., 830., 850., 1024., 1280.] {
                cx.simulate_window_resize(handle, size(px(width), px(height)));
                if let Err(error) = reach_line(cx, handle) {
                    missed.push(format!("{width}x{height}, rem {rem}: {error}"));
                }
            }
        }
    }
    assert!(missed.is_empty(), "unreachable: {missed:#?}");
    // Status text: it has no click action of its own (Refresh is the button).
    assert!(cx.read(|cx| view.read(cx).state().loaded().is_some()));
    assert_eq!(
        look(cx, handle, |window, _| window
            .find("auto-refresh")
            .disabled()),
        None,
        "not a control"
    );
}

#[gpui_kit::test]
fn a_host_that_failed_to_start_is_named_on_the_line(cx: &mut TestAppContext) {
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "no host");
    let (handle, _) = open_with(
        cx,
        root,
        Err("engine host startup failed: test\u{7}".into()),
    );
    assert_eq!(
        auto_refresh(cx, handle),
        (
            "Automatic refresh: unavailable: engine host startup failed: test\\u{7}. Use \
             Refresh."
                .to_string(),
            Some(Role::Status)
        )
    );
}

// Real engine host, in-process: the feed, the re-request and the release.

fn open_with(
    cx: &mut TestAppContext,
    root: std::path::PathBuf,
    engine: Result<EngineClient, String>,
) -> (AnyWindowHandle, Entity<DesktopApp>) {
    cx.update(gpui_kit::init);
    let opened = cx.update(|cx| {
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        open_desktop_with_engine(
            cx,
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            Some(root),
            engine,
        )
        .expect("the shell opens on the test platform")
    });
    cx.run_until_parked();
    opened
}

/// The host's current observation; a feed's first value is immediate.
fn now(client: &EngineClient) -> SourceWatchState {
    let mut feed = client.source_changes();
    let next = pin!(feed.next());
    match next.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(Some(state)) => state,
        other => panic!("the first observation is immediate: {other:?}"),
    }
}

/// The engine threads wake the foreground; bound the wait (10 s).
fn wait_until(
    cx: &mut TestAppContext,
    what: &str,
    mut done: impl FnMut(&mut TestAppContext) -> bool,
) {
    for _ in 0..2000 {
        cx.run_until_parked();
        if done(cx) {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("{what} within 10 s");
}

/// Await the stop, then join off the foreground (as tests/bridge.rs does).
async fn stop(host: EngineHost, client: &EngineClient) {
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    let foreground = thread::current().id();
    thread::spawn(move || {
        assert_ne!(thread::current().id(), foreground);
        host.join().unwrap();
    })
    .join()
    .unwrap();
}

#[gpui_kit::test]
async fn a_failed_watch_says_off_and_refresh_asks_again(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "rearm");
    let (host, client) = EngineHost::start().unwrap();
    let (handle, view) = open_with(cx, root, Ok(client.clone()));
    wait_until(cx, "the watch is armed", |cx| {
        auto_refresh(cx, handle).0 == ON
    });
    let context = loaded_context(cx, &view);
    assert_eq!(now(&client).context.as_ref(), Some(&context));

    // Refresh while the watch is on asks the host nothing: a repeated
    // request for an armed context publishes nothing, so asking would leave
    // the line on "starting".
    click(cx, handle, "refresh-catalog");
    wait_until(cx, "the manual refresh", |cx| !refreshing(cx, &view));
    assert_eq!(auto_refresh(cx, handle).0, ON, "the watch stays on");
    assert_eq!(now(&client).status, SourceWatchStatus::Armed);

    // The host's watch stops (it reports Idle, which names no context), and
    // the Desktop hears that its watch failed.
    client.unwatch_source();
    wait_until(cx, "the host is idle", |_| {
        now(&client).status == SourceWatchStatus::Idle
    });
    send(
        cx,
        &view,
        observed(
            &context,
            0,
            SourceWatchStatus::Failed("notifications stopped".into()),
        ),
    );
    assert_eq!(
        auto_refresh(cx, handle),
        (
            "Automatic refresh: off: notifications stopped. Use Refresh.".to_string(),
            Some(Role::Status)
        )
    );
    // Nothing asks again on its own.
    thread::sleep(Duration::from_millis(100));
    cx.run_until_parked();
    assert_eq!(now(&client).status, SourceWatchStatus::Idle);

    click(cx, handle, "refresh-catalog");
    wait_until(cx, "Refresh re-armed the watch", |cx| {
        auto_refresh(cx, handle).0 == ON
    });
    let state = now(&client);
    assert_eq!(state.context.as_ref(), Some(&context));
    assert_eq!(state.status, SourceWatchStatus::Armed);
    cx.run_until_parked();
    stop(host, &client).await;
}

#[gpui_kit::test]
async fn releasing_the_window_stops_the_watch(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "release");
    let (host, client) = EngineHost::start().unwrap();
    let (handle, view) = open_with(cx, root, Ok(client.clone()));
    wait_until(cx, "the watch is armed", |cx| {
        auto_refresh(cx, handle).0 == ON
    });
    let context = loaded_context(cx, &view);
    assert_eq!(now(&client).context.as_ref(), Some(&context));
    assert_eq!(now(&client).status, SourceWatchStatus::Armed);

    drop(view);
    cx.update_window(handle, |_, window, _| window.remove_window())
        .unwrap();
    wait_until(cx, "the released view unwatched", |_| {
        let state = now(&client);
        state.context.is_none() && state.status == SourceWatchStatus::Idle
    });
    stop(host, &client).await;
}

#[gpui_kit::test]
async fn a_stopped_host_turns_the_line_off_and_refresh_still_works(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let root = checkout(temp.path(), "stopped");
    let (host, client) = EngineHost::start().unwrap();
    let (handle, view) = open_with(cx, root, Ok(client.clone()));
    wait_until(cx, "the watch is armed", |cx| {
        auto_refresh(cx, handle).0 == ON
    });

    // The host stops while the window stays open: its feed ends, so the
    // line must stop claiming a live watch.
    stop(host, &client).await;
    wait_until(cx, "the line leaves on", |cx| {
        auto_refresh(cx, handle).0 != ON
    });
    assert_eq!(
        auto_refresh(cx, handle),
        (
            "Automatic refresh: unavailable: the engine stopped watching the checkout. \
             Use Refresh."
                .to_string(),
            Some(Role::Status)
        )
    );

    // Manual Refresh still reloads through the Desktop's own session, and
    // asks the stopped host nothing.
    click(cx, handle, "refresh-catalog");
    wait_until(cx, "the manual refresh", |cx| !refreshing(cx, &view));
    assert_eq!(
        text_of(cx, handle, "refresh-note"),
        "Refreshed: no changes."
    );
    assert!(
        auto_refresh(cx, handle)
            .0
            .starts_with("Automatic refresh: unavailable")
    );
}
