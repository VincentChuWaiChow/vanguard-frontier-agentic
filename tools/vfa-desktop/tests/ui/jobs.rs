//! Task 6.6: the validation surface through Kit's in-process harness, over a
//! real engine host with a journal in a temporary profile and real `npm` runs
//! in a temporary checkout (record evals/task-6.6.md, checks 1 to 14).
//! Headless: not native rendering, input or AT evidence.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::task::{Context, Waker};
use std::thread;
use std::time::Duration;

use gpui_kit::test::{TestEventExt as _, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, InputEvent as _, Pixels, ScrollDelta,
    ScrollEvent, SharedString, Size, TestAppContext, WindowBounds, WindowOptions, point, px, size,
};
use vfa_desktop::app::{Closing, DesktopApp, Surface, open_desktop_recording};
use vfa_desktop::catalog::Collection;
use vfa_desktop::engine_start::{EngineStart, start_engine};
use vfa_desktop::jobs::tail::TAIL_LINES;
use vfa_desktop::jobs::{GATES_LISTED, Listing, NOT_TRUSTED, Phase};
use vfa_engine::engine::contracts::ShutdownChoice;
use vfa_engine::engine::runtime::EngineHost;
use vfa_engine::engine::validation::{RunState, ValidationTarget};

use super::catalog::{click, text_of};
use super::context::{checkout, look};
use super::watch::{main_region, wheel_main};

/// Appends its name to a log beside the checkout, prints a line and exits
/// with the code it was given.
const MARK: &str = r#"import fs from "node:fs";
fs.appendFileSync("../ran.log", process.argv[2] + "\n");
console.log("marked " + process.argv[2]);
process.exit(Number(process.argv[3] ?? 0));
"#;

/// Marks that it runs and then stays until it is stopped.
const SLOW: &str = r#"import fs from "node:fs";
fs.appendFileSync("../ran.log", "slow\n");
console.log("slow started");
setInterval(() => {}, 1000);
"#;

/// More lines than the screen keeps, then a value shaped like a token. The
/// value is built from parts, here and in the script.
const LOUD: &str = r#"for (let line = 0; line < 260; line += 1) console.log("line " + line);
console.log("token " + "gh" + "p_" + "a".repeat(40));
"#;

const GATES: &str = r#"
[[gate]]
name = "first"
command = "npm"
args = ["run", "validate:first"]

[[gate]]
name = "second"
command = "npm"
args = ["run", "validate:second"]
depends_on = ["first"]

[[gate]]
name = "bad"
command = "npm"
args = ["run", "validate:bad"]

[[gate]]
name = "after-bad"
command = "npm"
args = ["run", "validate:second"]
depends_on = ["bad"]

[[gate]]
name = "slow"
command = "npm"
args = ["run", "validate:slow"]

[[gate]]
name = "loud"
command = "npm"
args = ["run", "validate:loud"]

[[gate]]
name = "odd"
command = "cargo"
args = ["test"]

[[gate]]
name = "typo"
command = "npm"
args = ["run", "validate:absent"]
"#;

/// The gates above, by their place in the list.
const SECOND: &str = "jobs-target-gate-1";
const BAD: &str = "jobs-target-gate-2";
const AFTER_BAD: &str = "jobs-target-gate-3";
const SLOW_GATE: &str = "jobs-target-gate-4";
const LOUD_GATE: &str = "jobs-target-gate-5";
const ODD: &str = "jobs-target-gate-6";
const TYPO: &str = "jobs-target-gate-7";
const FULL: &str = "jobs-target-full";

fn write(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A loadable checkout whose package scripts are the fixtures above.
fn project(temp: &Path) -> PathBuf {
    let root = checkout(temp, "checkout");
    let package = serde_json::json!({
        "name": "@raishin/vanguard-frontier-agentic",
        "scripts": {
            "validate": "node scripts/mark.mjs full",
            "validate:first": "node scripts/mark.mjs first",
            "validate:second": "node scripts/mark.mjs second",
            "validate:bad": "node scripts/mark.mjs bad 3",
            "validate:slow": "node scripts/slow.mjs",
            "validate:loud": "node scripts/loud.mjs",
        },
    });
    for (file, text) in [
        ("package.json", package.to_string().as_str()),
        ("package-lock.json", "{}"),
        ("scripts/mark.mjs", MARK),
        ("scripts/slow.mjs", SLOW),
        ("scripts/loud.mjs", LOUD),
        ("gates.toml", GATES),
    ] {
        write(&root.join(file), text);
    }
    root
}

/// What the scripts wrote, in the order they ran.
fn ran(temp: &Path) -> String {
    std::fs::read_to_string(temp.join("ran.log")).unwrap_or_default()
}

/// The production start, with its profile in the test's own directory.
fn recorded(temp: &Path) -> EngineStart {
    start_engine(Some(&temp.join("profile"))).expect("the engine host starts")
}

fn open_with(
    cx: &mut TestAppContext,
    root: PathBuf,
    start: &EngineStart,
) -> (AnyWindowHandle, Entity<DesktopApp>) {
    open_in(cx, root, start, size(px(1280.), px(800.)))
}

fn open_in(
    cx: &mut TestAppContext,
    root: PathBuf,
    start: &EngineStart,
    size: Size<Pixels>,
) -> (AnyWindowHandle, Entity<DesktopApp>) {
    cx.update(gpui_kit::init);
    let engine = Ok((start.client.clone(), start.unrecorded.clone()));
    let opened = cx.update(|cx| {
        let bounds = Bounds::centered(None, size, cx);
        open_desktop_recording(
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

/// A real host answers in real time: tick the scheduler until it has. npm
/// takes a moment to start, and a loaded machine longer.
fn wait_until(
    cx: &mut TestAppContext,
    what: &str,
    mut done: impl FnMut(&mut TestAppContext) -> bool,
) {
    for _ in 0..12_000 {
        cx.run_until_parked();
        if done(cx) {
            return;
        }
        thread::sleep(Duration::from_millis(5));
        // The timers of the app run on the harness's own clock.
        cx.executor().advance_clock(Duration::from_millis(16));
    }
    panic!("{what} within 60 s");
}

fn stop(start: EngineStart) {
    let EngineStart { host, client, .. } = start;
    drop(client.request_shutdown(ShutdownChoice::Wait));
    join(host);
}

/// Join off the foreground, as tests/bridge.rs does.
fn join(host: EngineHost) {
    thread::spawn(move || host.join().unwrap()).join().unwrap();
}

fn shown(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &str) -> Option<String> {
    let id = SharedString::from(id.to_string());
    look(cx, handle, move |window, _| {
        window.try_find(id).map(|found| {
            found
                .label()
                .or(found.value())
                .unwrap_or_default()
                .to_string()
        })
    })
}

fn is_disabled(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &str) -> bool {
    let id = SharedString::from(id.to_string());
    look(cx, handle, move |window, _| {
        window.find(id).disabled() == Some(true)
    })
}

fn phase(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Phase {
    cx.read(|cx| view.read(cx).jobs().read(cx).phase().clone())
}

fn run_state(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Option<RunState> {
    cx.read(|cx| view.read(cx).jobs().read(cx).run_state())
}

fn settled(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> bool {
    cx.read(|cx| !view.read(cx).jobs().read(cx).is_working())
}

/// Every output line the screen holds.
fn output(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Vec<String> {
    cx.read(|cx| {
        let jobs = view.read(cx).jobs().read(cx);
        jobs.tail().lines().map(|line| line.text.clone()).collect()
    })
}

/// Open the validation surface of a loaded checkout and wait for its gates.
fn opened(
    cx: &mut TestAppContext,
    temp: &Path,
    start: &EngineStart,
) -> (AnyWindowHandle, Entity<DesktopApp>) {
    opened_in(cx, temp, start, size(px(1280.), px(800.)))
}

fn opened_in(
    cx: &mut TestAppContext,
    temp: &Path,
    start: &EngineStart,
    size: Size<Pixels>,
) -> (AnyWindowHandle, Entity<DesktopApp>) {
    let (handle, view) = open_in(cx, project(temp), start, size);
    wait_until(cx, "the checkout is loaded", |cx| {
        cx.read(|cx| view.read(cx).state().loaded().is_some())
    });
    click(cx, handle, "nav-validation");
    wait_until(cx, "the gates are listed", |cx| {
        shown(cx, handle, "jobs-listing").is_some_and(|text| text.contains("gates are defined"))
    });
    wait_until(cx, "the records are ready", |cx| {
        shown(cx, handle, "jobs-recording").as_deref() == Some("Records: ready.")
    });
    (handle, view)
}

/// Choose a target and wait for the engine's trust question.
fn asked(cx: &mut TestAppContext, handle: AnyWindowHandle, view: &Entity<DesktopApp>, id: &str) {
    click(cx, handle, id);
    wait_until(cx, "the trust question", |cx| {
        matches!(phase(cx, view), Phase::Question(_))
    });
}

/// Trust the question, then Run, then wait for the step's end.
fn trusted_run(cx: &mut TestAppContext, handle: AnyWindowHandle, view: &Entity<DesktopApp>) {
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, view) == Phase::Trusted
    });
    click(cx, handle, "jobs-run");
    wait_until(cx, "the step has ended", |cx| {
        settled(cx, view) && !matches!(phase(cx, view), Phase::Trusted | Phase::Running { .. })
    });
}

fn saved(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &str) {
    wait_until(cx, "the record is saved", |cx| {
        shown(cx, handle, id).as_deref() == Some("Record: the start and the end are saved.")
    });
}

// Checks 1 and 3.
#[gpui_kit::test]
fn a_full_run_by_pointer_succeeds_only_as_the_engine_reports(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    assert_eq!(shown(cx, handle, "jobs-run-state"), None, "no run yet");

    asked(cx, handle, &view, FULL);
    let title = text_of(cx, handle, "jobs-question-title");
    assert!(title.contains("validate"), "{title}");
    // What the engine asks is what is shown (R15.8): why, how far the answer
    // reaches, what the run may do, its programs and its files.
    let Phase::Question(question) = phase(cx, &view) else {
        unreachable!("asked above")
    };
    assert!(
        question.reason.starts_with("You have not trusted"),
        "{question:?}"
    );
    assert!(!question.scope.is_empty());
    assert!(
        question.privileges.ends_with("This is not a sandbox."),
        "{question:?}"
    );
    assert!(
        question
            .effects
            .iter()
            .any(|effect| effect == "may use the network"),
        "{question:?}"
    );
    assert!(
        question
            .programs
            .iter()
            .any(|program| program.starts_with("Node.js (node): ")),
        "{question:?}"
    );
    for file in ["package.json", "scripts/mark.mjs"] {
        assert!(
            question.files.iter().any(|path| path == file),
            "{question:?}"
        );
    }
    assert_eq!(question.parts(), 1, "{question:?}");
    assert_eq!(shown(cx, handle, "jobs-question-more"), None);
    let lines: Vec<String> = (0..40)
        .filter_map(|index| shown(cx, handle, &format!("jobs-question-{index}")))
        .collect();
    for said in [
        question.reason.as_str(),
        question.scope.as_str(),
        question.privileges.as_str(),
        "File scripts/mark.mjs",
    ] {
        assert!(
            lines.iter().any(|line| line == said),
            "{said:?} is not shown: {lines:?}"
        );
    }
    assert_eq!(shown(cx, handle, "jobs-run"), None, "no Run before trust");
    assert_eq!(ran(temp.path()), "", "choosing a target starts nothing");

    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    let note = text_of(cx, handle, "jobs-trusted");
    assert!(
        note.ends_with("Nothing runs until you choose Run."),
        "{note}"
    );
    // Real time passes, and still nothing has run.
    thread::sleep(Duration::from_millis(300));
    cx.run_until_parked();
    assert_eq!(ran(temp.path()), "", "trust starts nothing");
    assert_eq!(run_state(cx, &view), Some(RunState::Unfinished));
    let state = text_of(cx, handle, "jobs-run-state");
    assert!(state.ends_with("Run: not finished."), "{state}");

    click(cx, handle, "jobs-run");
    wait_until(cx, "the run has ended", |cx| {
        phase(cx, &view) == Phase::Done
    });
    assert_eq!(ran(temp.path()), "full\n");
    assert_eq!(run_state(cx, &view), Some(RunState::Succeeded));
    let state = text_of(cx, handle, "jobs-run-state");
    assert!(state.ends_with("Run: SUCCEEDED."), "{state}");
    let step = text_of(cx, handle, "jobs-step-0");
    assert!(step.contains("validate: SUCCEEDED."), "{step}");
    assert!(
        step.contains("The process ended with exit code 0."),
        "{step}"
    );
    saved(cx, handle, "jobs-step-0-record");
    wait_until(cx, "the output arrived", |cx| {
        output(cx, &view).iter().any(|line| line == "marked full")
    });
    stop(start);
}

// Check 2: the same run with the keyboard alone.
#[gpui_kit::test]
fn a_full_run_by_keyboard_alone(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = open_with(cx, project(temp.path()), &start);
    wait_until(cx, "the checkout is loaded", |cx| {
        cx.read(|cx| view.read(cx).state().loaded().is_some())
    });
    // Tab to the control, then activate it with `key`.
    let activate = |cx: &mut TestAppContext, id: &'static str, key: &str| {
        look(cx, handle, |window, cx| {
            for _ in 0..200 {
                if window.try_find(id).and_then(|found| found.focused()) == Some(true) {
                    window.press(key, cx);
                    return;
                }
                window.press("tab", cx);
                window.render_frame(cx);
            }
            panic!("Tab never reached {id}");
        });
    };
    activate(cx, "nav-validation", "enter");
    assert_eq!(cx.read(|cx| view.read(cx).surface()), Surface::Validation);
    wait_until(cx, "the gates and the records", |cx| {
        shown(cx, handle, FULL).is_some()
            && shown(cx, handle, "jobs-recording").as_deref() == Some("Records: ready.")
            && settled(cx, &view)
    });
    activate(cx, FULL, "space");
    wait_until(cx, "the trust question", |cx| {
        matches!(phase(cx, &view), Phase::Question(_)) && settled(cx, &view)
    });
    activate(cx, "jobs-trust", "enter");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted && settled(cx, &view)
    });
    assert_eq!(ran(temp.path()), "");
    activate(cx, "jobs-run", "enter");
    wait_until(cx, "the run has ended", |cx| {
        phase(cx, &view) == Phase::Done
    });
    assert_eq!(ran(temp.path()), "full\n");
    assert_eq!(run_state(cx, &view), Some(RunState::Succeeded));
    stop(start);
}

// Check 4.
#[gpui_kit::test]
fn not_trusting_starts_nothing_and_can_be_reviewed_again(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    asked(cx, handle, &view, FULL);
    click(cx, handle, "jobs-distrust");
    wait_until(cx, "the refusal", |cx| {
        phase(cx, &view) == Phase::Refused(NOT_TRUSTED.into())
    });
    assert_eq!(text_of(cx, handle, "jobs-refusal"), NOT_TRUSTED);
    assert_eq!(shown(cx, handle, "jobs-run"), None);
    assert_eq!(run_state(cx, &view), Some(RunState::Unfinished));

    click(cx, handle, "jobs-review");
    wait_until(cx, "the question again", |cx| {
        matches!(phase(cx, &view), Phase::Question(_))
    });
    assert_eq!(ran(temp.path()), "");
    stop(start);
}

// Check 5.
#[gpui_kit::test]
fn a_failing_script_is_failed_with_its_exit_code(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    asked(cx, handle, &view, BAD);
    trusted_run(cx, handle, &view);
    assert_eq!(phase(cx, &view), Phase::Done);
    assert_eq!(run_state(cx, &view), Some(RunState::Failed));
    let step = text_of(cx, handle, "jobs-step-0");
    assert!(step.contains("bad: FAILED."), "{step}");
    assert!(step.contains("exit code 3"), "{step}");
    let state = text_of(cx, handle, "jobs-run-state");
    assert!(state.ends_with("Run: FAILED."), "{state}");
    assert!(!state.contains("SUCCEEDED"), "{state}");
    // The outcome and the record are separate facts: a failure is saved too.
    saved(cx, handle, "jobs-step-0-record");
    stop(start);
}

// Check 6.
#[gpui_kit::test]
fn each_step_needs_its_own_review_and_its_own_run(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    asked(cx, handle, &view, SECOND);
    let waiting = text_of(cx, handle, "jobs-step-1");
    assert!(waiting.contains("second: WAITING."), "{waiting}");
    trusted_run(cx, handle, &view);
    // The first step succeeded. The second is asked about and has not run.
    assert!(matches!(phase(cx, &view), Phase::Question(_)));
    assert_eq!(ran(temp.path()), "first\n");
    assert_eq!(
        run_state(cx, &view),
        Some(RunState::Unfinished),
        "one step of two is no success"
    );
    let state = text_of(cx, handle, "jobs-run-state");
    assert!(state.ends_with("Run: not finished."), "{state}");
    trusted_run(cx, handle, &view);
    assert_eq!(ran(temp.path()), "first\nsecond\n");
    assert_eq!(run_state(cx, &view), Some(RunState::Succeeded));
    saved(cx, handle, "jobs-step-0-record");
    saved(cx, handle, "jobs-step-1-record");

    // A failed prerequisite: the step after it is never started.
    asked(cx, handle, &view, AFTER_BAD);
    trusted_run(cx, handle, &view);
    assert_eq!(phase(cx, &view), Phase::Done);
    assert_eq!(run_state(cx, &view), Some(RunState::Failed));
    let after = text_of(cx, handle, "jobs-step-1");
    assert!(after.contains("after-bad: NOT_STARTED."), "{after}");
    assert!(after.contains("because bad did not succeed"), "{after}");
    assert_eq!(ran(temp.path()), "first\nsecond\nbad\n");
    stop(start);
}

// Checks 7 and 8.
#[gpui_kit::test]
fn a_running_step_locks_the_checkout_and_cancel_is_no_success(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    let other = checkout(temp.path(), "other");
    asked(cx, handle, &view, SLOW_GATE);
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    click(cx, handle, "jobs-run");
    wait_until(cx, "the script runs", |_| ran(temp.path()) == "slow\n");
    wait_until(cx, "its output is shown", |cx| {
        output(cx, &view).iter().any(|line| line == "slow started")
    });
    let running = text_of(cx, handle, "jobs-running");
    assert!(running.starts_with("RUNNING slow, operation "), "{running}");
    assert!(cx.read(|cx| view.read(cx).is_locked()));
    assert!(is_disabled(cx, handle, FULL), "no other run beside it");

    // Another checkout cannot be loaded while the step runs.
    view.update(cx, |app, cx| app.load(other.clone(), cx));
    cx.run_until_parked();
    let loaded = |cx: &mut TestAppContext| {
        cx.read(|cx| {
            let app = view.read(cx);
            app.state()
                .loaded()
                .map(|snapshot| snapshot.context().source().root().to_path_buf())
        })
    };
    assert_ne!(loaded(cx), std::fs::canonicalize(&other).ok());
    assert!(matches!(phase(cx, &view), Phase::Running { .. }));

    click(cx, handle, "jobs-cancel");
    let note = text_of(cx, handle, "jobs-cancel-note");
    assert!(note.starts_with("Cancellation was asked for."), "{note}");
    wait_until(cx, "the step has ended", |cx| {
        phase(cx, &view) == Phase::Done
    });
    assert_eq!(run_state(cx, &view), Some(RunState::Failed));
    // The engine's own word: CANCELLED where it verified that the child
    // processes ended (Windows), FAILED where it could not (Unix).
    let step = text_of(cx, handle, "jobs-step-0");
    assert!(
        step.contains("slow: CANCELLED.")
            || (step.contains("slow: FAILED.")
                && step.contains("It is not verified that its child processes ended.")),
        "{step}"
    );
    assert!(
        step.contains("The engine stopped the process on request"),
        "{step}"
    );
    assert!(step.contains("Cancellation was asked for."), "{step}");
    assert!(!step.contains("SUCCEEDED"), "{step}");
    saved(cx, handle, "jobs-step-0-record");

    // Ended: the checkout is free again.
    wait_until(cx, "the lock is gone", |cx| {
        cx.read(|cx| !view.read(cx).is_locked())
    });
    view.update(cx, |app, cx| app.load(other.clone(), cx));
    wait_until(cx, "the other checkout is loaded", |cx| {
        loaded(cx) == std::fs::canonicalize(&other).ok()
    });
    // The run was of the first checkout: it is gone with it.
    wait_until(cx, "the run is forgotten", |cx| {
        settled(cx, &view) && phase(cx, &view) == Phase::Idle
    });
    assert_eq!(run_state(cx, &view), None);
    stop(start);
}

// Check 9.
#[gpui_kit::test]
fn the_output_is_a_bounded_tail_without_the_token(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    asked(cx, handle, &view, LOUD_GATE);
    trusted_run(cx, handle, &view);
    assert_eq!(run_state(cx, &view), Some(RunState::Succeeded));
    wait_until(cx, "the last line arrived", |cx| {
        output(cx, &view)
            .iter()
            .any(|line| line.starts_with("token "))
    });
    let lines = output(cx, &view);
    assert_eq!(lines.len(), TAIL_LINES);
    let token = format!("{}{}", "gh", "p_");
    assert!(
        lines.iter().all(|line| !line.contains(&token)),
        "a token-shaped value is shown: {:?}",
        lines.last()
    );
    assert!(
        !lines.iter().any(|line| line == "line 0"),
        "the tail forgot"
    );
    let note = text_of(cx, handle, "jobs-output-note");
    assert!(
        note.starts_with(&format!("Showing the last {TAIL_LINES} delivered lines.")),
        "{note}"
    );
    assert!(note.contains("earlier lines are not shown"), "{note}");
    let title = text_of(cx, handle, "jobs-output-title");
    assert!(title.starts_with("Output of loud"), "{title}");

    // The output scrolls by keyboard alone (R13.1).
    let scrolled =
        |cx: &mut TestAppContext| cx.read(|cx| view.read(cx).jobs().read(cx).scrolled().1);
    look(cx, handle, |window, cx| {
        for _ in 0..40 {
            if window.find("jobs-output").focused() == Some(true) {
                break;
            }
            window.press("tab", cx);
        }
        assert_eq!(window.find("jobs-output").focused(), Some(true));
    });
    // The output followed its newest line while it arrived.
    let end = scrolled(cx);
    assert!(end > 0.0, "the newest line is in view");
    look(cx, handle, |window, cx| window.press("home", cx));
    assert_eq!(scrolled(cx), 0.0);
    look(cx, handle, |window, cx| window.press("pagedown", cx));
    let page = scrolled(cx);
    assert!(page > 0.0 && page < end, "Page Down scrolls by a page");
    look(cx, handle, |window, cx| window.press("end", cx));
    assert_eq!(scrolled(cx), end, "End is where the newest line is");

    // Another checkout: the output was of a run that is gone with the first.
    let other = checkout(temp.path(), "other");
    view.update(cx, |app, cx| app.load(other.clone(), cx));
    wait_until(cx, "the run is forgotten", |cx| {
        settled(cx, &view)
            && phase(cx, &view) == Phase::Idle
            && cx.read(|cx| view.read(cx).state().loaded().is_some())
            && shown(cx, handle, "jobs-output-title").is_none()
    });
    assert!(output(cx, &view).is_empty(), "no line of the old run stays");
    stop(start);
}

// Checks 10 and 14: no journal, so nothing runs, and the catalog works.
#[gpui_kit::test]
fn without_a_journal_the_screen_says_why_and_offers_no_run(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    // A relative profile path is refused; nothing stands in for it.
    let start = start_engine(Some(Path::new("relative/profile"))).unwrap();
    let reason = start.unrecorded.clone().expect("no journal");
    assert!(reason.contains("must be absolute"), "{reason}");
    assert!(!Path::new("relative/profile").exists());

    let (handle, view) = open_with(cx, project(temp.path()), &start);
    wait_until(cx, "the checkout is loaded", |cx| {
        cx.read(|cx| view.read(cx).state().loaded().is_some())
    });
    click(cx, handle, "nav-validation");
    wait_until(cx, "the gates are listed", |cx| {
        shown(cx, handle, FULL).is_some() && settled(cx, &view)
    });
    let recording = text_of(cx, handle, "jobs-recording");
    assert!(
        recording.starts_with("Runs are off, because nothing can be recorded:"),
        "{recording}"
    );
    assert!(recording.contains("must be absolute"), "{recording}");
    assert_eq!(shown(cx, handle, "jobs-retry-records"), None);

    asked(cx, handle, &view, FULL);
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted && settled(cx, &view)
    });
    assert!(is_disabled(cx, handle, "jobs-run"));
    let note = text_of(cx, handle, "jobs-trusted");
    assert!(
        note.ends_with("nothing can be recorded now, so Run is off."),
        "{note}"
    );
    // Neither the control nor the action behind it starts anything.
    click(cx, handle, "jobs-run");
    view.update(cx, |app, cx| {
        app.jobs().clone().update(cx, |jobs, cx| jobs.run(cx))
    });
    thread::sleep(Duration::from_millis(300));
    cx.run_until_parked();
    assert_eq!(phase(cx, &view), Phase::Trusted);
    assert_eq!(ran(temp.path()), "");

    // Browsing works as before.
    click(cx, handle, "nav-catalog");
    assert_eq!(cx.read(|cx| view.read(cx).surface()), Surface::Catalog);
    assert!(shown(cx, handle, "collection-agents").is_some());
    stop(start);
}

// Check 11.
#[gpui_kit::test]
fn a_second_owner_of_the_profile_browses_only(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let first = recorded(temp.path());
    assert_eq!(first.unrecorded, None);
    let second = recorded(temp.path());
    let reason = second.unrecorded.clone().expect("the profile is owned");
    assert!(
        reason.contains("already owned by another session"),
        "{reason}"
    );

    // The first owner still runs and records.
    let (handle, view) = opened(cx, temp.path(), &first);
    asked(cx, handle, &view, FULL);
    trusted_run(cx, handle, &view);
    assert_eq!(run_state(cx, &view), Some(RunState::Succeeded));
    saved(cx, handle, "jobs-step-0-record");
    stop(second);
    stop(first);
}

// Check 12.
#[gpui_kit::test]
fn a_gate_that_cannot_be_run_from_here_is_refused_by_name(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    for (id, said) in [
        (
            ODD,
            "The gate odd runs `cargo test`, and only `npm run <script>`",
        ),
        (
            TYPO,
            "The gate typo runs the package script validate:absent, which package.json",
        ),
    ] {
        click(cx, handle, id);
        wait_until(cx, "the refusal", |cx| {
            settled(cx, &view) && matches!(phase(cx, &view), Phase::Refused(_))
        });
        let refusal = text_of(cx, handle, "jobs-refusal");
        assert!(refusal.starts_with(said), "{refusal}");
        assert_eq!(run_state(cx, &view), None, "no run was planned");
        assert_eq!(shown(cx, handle, "jobs-run"), None);
        assert_eq!(shown(cx, handle, "jobs-review"), None, "nothing to review");
    }
    assert_eq!(ran(temp.path()), "");
    stop(start);
}

/// Ask the application whether its window may close, as the window's close
/// hook does. Kit's harness cannot press the close button itself, so the
/// hook's own registration is not covered here. `true`: it may close.
fn close(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> bool {
    let closes = view.update(cx, |app, cx| app.should_close(cx));
    cx.run_until_parked();
    closes
}

fn is_open(cx: &mut TestAppContext, handle: AnyWindowHandle) -> bool {
    cx.update_window(handle, |_, _, _| ()).is_ok()
}

/// Start the slow gate and wait until its script runs.
fn slow_step(
    cx: &mut TestAppContext,
    temp: &Path,
    handle: AnyWindowHandle,
    view: &Entity<DesktopApp>,
) {
    asked(cx, handle, view, SLOW_GATE);
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, view) == Phase::Trusted
    });
    click(cx, handle, "jobs-run");
    wait_until(cx, "the script runs", |_| ran(temp) == "slow\n");
}

fn closing(cx: &mut TestAppContext, view: &Entity<DesktopApp>) -> Option<Closing> {
    cx.read(|cx| view.read(cx).closing())
}

// R9.7: a close while a step runs needs a wait-or-cancel choice.
#[gpui_kit::test]
fn closing_with_a_running_step_waits_for_a_choice_and_for_the_step(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    slow_step(cx, temp.path(), handle, &view);

    assert!(!close(cx, &view), "the window stays while the step runs");
    assert_eq!(closing(cx, &view), Some(Closing::Asked));
    let text = text_of(cx, handle, "closing-text");
    assert!(text.starts_with("A validation step is running."), "{text}");
    let focused = look(cx, handle, |window, _| window.find("closing-bar").focused());
    assert_eq!(focused, Some(true), "the choice has the keyboard focus");

    // Keep it open: nothing closes and nothing is cancelled.
    click(cx, handle, "closing-stay");
    assert_eq!(closing(cx, &view), None);
    assert_eq!(shown(cx, handle, "closing-bar"), None);
    assert!(matches!(
        phase(cx, &view),
        Phase::Running { cancel: None, .. }
    ));

    // Wait: the window stays until the step has ended, and the step runs on.
    assert!(!close(cx, &view));
    click(cx, handle, "closing-wait");
    assert_eq!(closing(cx, &view), Some(Closing::Waiting));
    assert_eq!(shown(cx, handle, "closing-wait"), None, "chosen once");
    thread::sleep(Duration::from_millis(300));
    cx.run_until_parked();
    assert!(is_open(cx, handle));
    assert!(matches!(
        phase(cx, &view),
        Phase::Running { cancel: None, .. }
    ));
    assert!(!close(cx, &view), "a second close asks nothing new");
    assert_eq!(closing(cx, &view), Some(Closing::Waiting));

    // The step ends (here because it is cancelled): the window closes.
    click(cx, handle, "jobs-cancel");
    wait_until(cx, "the window closed", |cx| !is_open(cx, handle));
    assert_eq!(
        phase(cx, &view),
        Phase::Done,
        "closed after the end, not before"
    );
    assert_eq!(run_state(cx, &view), Some(RunState::Failed));
    stop(start);
}

// R9.7: the other choice, and a close with nothing running.
#[gpui_kit::test]
fn cancel_then_close_ends_the_step_first(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    slow_step(cx, temp.path(), handle, &view);
    assert!(!close(cx, &view));
    click(cx, handle, "closing-cancel");
    assert_eq!(closing(cx, &view), Some(Closing::Cancelling));
    assert!(is_open(cx, handle), "not before the engine reports the end");
    wait_until(cx, "the window closed", |cx| !is_open(cx, handle));
    assert_eq!(phase(cx, &view), Phase::Done);
    assert_eq!(run_state(cx, &view), Some(RunState::Failed));
    let step = cx.read(|cx| view.read(cx).jobs().read(cx).steps()[0].text.clone());
    assert!(!step.succeeded);
    assert!(
        step.details
            .iter()
            .any(|line| line == "Cancellation was asked for.")
    );
    stop(start);

    // Nothing runs: the window closes at once, with no question.
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    asked(cx, handle, &view, FULL);
    assert!(close(cx, &view), "a question is not a running step");
    assert_eq!(ran(temp.path()), "");
    stop(start);
}

// R9.7: the step ends before a choice is made, so nothing is left to decide.
#[gpui_kit::test]
fn a_close_that_was_never_answered_does_not_close_later(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    slow_step(cx, temp.path(), handle, &view);
    assert!(!close(cx, &view));
    assert_eq!(closing(cx, &view), Some(Closing::Asked));
    click(cx, handle, "jobs-cancel");
    wait_until(cx, "the step has ended", |cx| {
        phase(cx, &view) == Phase::Done && settled(cx, &view)
    });
    cx.run_until_parked();
    assert!(
        is_open(cx, handle),
        "no choice was made, so the window stays"
    );
    assert_eq!(closing(cx, &view), None);
    assert_eq!(shown(cx, handle, "closing-bar"), None);
    // A close before the record is saved would wait for it.
    saved(cx, handle, "jobs-step-0-record");
    assert!(
        close(cx, &view),
        "nothing runs now, and the record is saved"
    );
    stop(start);
}

// R9.7: a Run whose answer is still out may start a step, so a close asks too.
#[gpui_kit::test]
fn a_close_right_after_run_waits_for_what_the_run_started(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    asked(cx, handle, &view, SLOW_GATE);
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    // Run, close and the cancel choice before the engine has answered the Run.
    let (closes, choice) = view.update(cx, |app, cx| {
        app.jobs().clone().update(cx, |jobs, cx| jobs.run(cx));
        let starting = app.jobs().read(cx).is_starting();
        assert!(starting, "the answer to the Run is still out");
        assert_eq!(app.jobs().read(cx).running_operation(), None);
        let closes = app.should_close(cx);
        let choice = app.quit_choice(cx);
        app.close_after_step(true, cx);
        (closes, choice)
    });
    assert!(!closes, "a step may still start");
    assert!(matches!(choice, ShutdownChoice::Cancel));
    assert_eq!(closing(cx, &view), Some(Closing::Cancelling));
    assert!(is_open(cx, handle));
    wait_until(cx, "the window closed", |cx| !is_open(cx, handle));
    // Whatever the Run started was asked to cancel and has ended.
    assert!(!matches!(phase(cx, &view), Phase::Running { .. }));
    assert_ne!(run_state(cx, &view), Some(RunState::Succeeded));
    let jobs = cx.read(|cx| view.read(cx).jobs().clone());
    assert!(!cx.read(|cx| jobs.read(cx).is_starting()));
    let step = cx.read(|cx| jobs.read(cx).steps()[0].text.clone());
    assert!(!step.succeeded);
    stop(start);
}

// A quit that is not the window's close cannot be refused: a running step is
// asked to stop, and with none the host is only waited for.
#[gpui_kit::test]
fn a_quit_asks_a_running_step_to_stop(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    let choice = |cx: &mut TestAppContext| cx.read(|cx| view.read(cx).quit_choice(cx));
    assert!(matches!(choice(cx), ShutdownChoice::Wait));
    slow_step(cx, temp.path(), handle, &view);
    assert!(matches!(choice(cx), ShutdownChoice::Cancel));
    click(cx, handle, "jobs-cancel");
    wait_until(cx, "the step has ended", |cx| {
        phase(cx, &view) == Phase::Done && settled(cx, &view)
    });
    assert!(matches!(choice(cx), ShutdownChoice::Wait));
    stop(start);
}

// On macOS nothing runs after the quit hooks: when they return, the running
// step has ended and the host has stopped.
#[gpui_kit::test]
fn a_quit_returns_after_the_running_step_has_ended(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    slow_step(cx, temp.path(), handle, &view);
    drop(view);
    cx.quit();
    let mut stopped = Box::pin(start.client.request_shutdown(ShutdownChoice::Wait).wait());
    let mut context = Context::from_waker(Waker::noop());
    assert!(stopped.as_mut().poll(&mut context).is_ready());
    stop(start);
}

// What the catalog asks of the engine while a validation job holds the
// session is done when the job lets go, not lost.
#[gpui_kit::test]
fn catalog_actions_during_a_job_happen_after_it(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    click(cx, handle, "nav-catalog");
    let selection = |cx: &mut TestAppContext| {
        cx.read(|cx| view.read(cx).engine_selection().map(|entity| entity.id))
    };
    let idle = |cx: &mut TestAppContext| cx.read(|cx| !view.read(cx).jobs().read(cx).is_working());

    // A row chosen while a job holds the session is chosen afterwards.
    view.update(cx, |app, cx| {
        app.jobs()
            .clone()
            .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
        assert!(app.jobs().read(cx).is_working());
        app.select_entity("alpha-agent", cx);
        assert_eq!(app.engine_selection(), None, "not on this thread, not now");
    });
    wait_until(cx, "the job is done", |cx| idle(cx));
    cx.run_until_parked();
    assert_eq!(selection(cx).as_deref(), Some("alpha-agent"));

    // Keys pressed in the list meanwhile each move one row, as without a job.
    let (ids, last) = cx.read(|cx| {
        let rows = view.read(cx).browser().rows();
        let ids: Vec<String> = rows.iter().map(|row| row.id.clone()).collect();
        let last = ids.len() - 1;
        (ids, last)
    });
    assert!(last >= 2, "{ids:?}");
    for (keys, row) in [
        (&["home", "down", "down"][..], 2),
        (&["end", "up"], last - 1),
    ] {
        tab_to(cx, handle, "entity-list-region");
        look(cx, handle, |window, cx| {
            view.update(cx, |app, cx| {
                app.jobs()
                    .clone()
                    .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
            });
            for key in keys {
                window.press(key, cx);
            }
            let app = view.read(cx);
            assert!(app.jobs().read(cx).is_working());
            assert_eq!(app.engine_selection(), None, "not on this thread, not now");
        });
        wait_until(cx, "the job is done", |cx| idle(cx));
        cx.run_until_parked();
        assert_eq!(
            selection(cx).as_deref(),
            Some(ids[row].as_str()),
            "{keys:?}"
        );
    }

    // Leaving for Providers while a job holds the session clears the
    // engine's selection afterwards: it holds one only while one is shown.
    view.update(cx, |app, cx| {
        app.jobs()
            .clone()
            .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
        assert!(app.jobs().read(cx).is_working());
        app.show_collection(Collection::Providers, cx);
    });
    wait_until(cx, "the job is done", |cx| idle(cx));
    cx.run_until_parked();
    assert_eq!(selection(cx), None);
    assert!(cx.read(|cx| view.read(cx).browser().selected().is_none()));

    // A provider is the Desktop's own row: chosen at once, job or not.
    let provider = cx.read(|cx| view.read(cx).browser().rows()[0].id.clone());
    let chosen = view.update(cx, |app, cx| {
        app.jobs()
            .clone()
            .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
        assert!(app.jobs().read(cx).is_working());
        app.select_entity(&provider, cx);
        app.browser()
            .selected()
            .map(|selection| selection.id.clone())
    });
    assert_eq!(chosen.as_deref(), Some(provider.as_str()));
    wait_until(cx, "the job is done", |cx| idle(cx));

    // The same, and a provider chosen before the job ends: the engine must
    // not keep the agent, which the screen does not show any more.
    view.update(cx, |app, cx| app.show_collection(Collection::Agents, cx));
    wait_until(cx, "the agents are shown", |cx| {
        cx.read(|cx| !view.read(cx).browser().is_pending())
    });
    view.update(cx, |app, cx| app.select_entity("alpha-agent", cx));
    assert_eq!(selection(cx).as_deref(), Some("alpha-agent"));
    view.update(cx, |app, cx| {
        app.jobs()
            .clone()
            .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
        app.show_collection(Collection::Providers, cx);
        app.select_entity(&provider, cx);
    });
    wait_until(cx, "the job is done", |cx| idle(cx));
    cx.run_until_parked();
    assert_eq!(selection(cx), None);

    // A row chosen during a job, then a refresh before the job ends: the
    // choice was made in data that is being replaced, and is not made later.
    view.update(cx, |app, cx| app.show_collection(Collection::Agents, cx));
    wait_until(cx, "the agents are shown", |cx| {
        cx.read(|cx| !view.read(cx).browser().is_pending())
    });
    view.update(cx, |app, cx| {
        app.jobs()
            .clone()
            .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
        app.select_entity("alpha-agent", cx);
        app.refresh(cx);
    });
    wait_until(cx, "the job and the refresh are done", |cx| {
        idle(cx) && cx.read(|cx| !view.read(cx).is_refreshing())
    });
    // The next job's end must not bring the old choice back.
    view.update(cx, |app, cx| {
        app.jobs()
            .clone()
            .update(cx, |jobs, cx| jobs.choose(ValidationTarget::Full, cx));
    });
    wait_until(cx, "the job is done", |cx| idle(cx));
    cx.run_until_parked();
    assert_eq!(selection(cx), None);
    assert_eq!(ran(temp.path()), "", "a chosen target starts nothing");
    stop(start);
}

fn focused(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &str) -> bool {
    let id = SharedString::from(id.to_string());
    look(cx, handle, |window, _| window.find(id).focused()) == Some(true)
}

/// Tab until `id` has the focus.
fn tab_to(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &str) {
    for _ in 0..60 {
        if focused(cx, handle, id) {
            return;
        }
        look(cx, handle, |window, cx| window.press("tab", cx));
    }
    panic!("Tab never reached {id}");
}

// R13.1: the focus survives what the screen does by itself, and a focused
// gate is in view.
#[gpui_kit::test]
fn the_keyboard_focus_is_kept_and_kept_in_view(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);

    // A refresh reads the gate definitions again: the list stays drawn and
    // the focused button keeps the focus.
    tab_to(cx, handle, "jobs-target-full");
    let jobs = cx.read(|cx| view.read(cx).jobs().clone());
    let removed = Rc::new(Cell::new(false));
    let seen = removed.clone();
    let watch = cx.update(|cx| {
        cx.observe(&jobs, move |jobs, cx| {
            if !matches!(jobs.read(cx).listing(), Listing::Loaded(_)) {
                seen.set(true);
            }
        })
    });
    view.update(cx, |app, cx| app.refresh(cx));
    assert!(cx.read(|cx| view.read(cx).is_refreshing()));
    wait_until(cx, "the refresh and the second read are done", |cx| {
        cx.read(|cx| {
            let app = view.read(cx);
            !app.is_refreshing() && !app.jobs().read(cx).is_working()
        })
    });
    cx.run_until_parked();
    assert!(focused(cx, handle, "jobs-target-full"));
    assert!(
        shown(cx, handle, "jobs-listing").is_some_and(|text| text.contains("gates are defined"))
    );
    assert!(!removed.get(), "the list was never taken away meanwhile");
    drop(watch);

    // The last gate is below the fold until it takes the focus.
    let gates = cx.read(|cx| match view.read(cx).jobs().read(cx).listing() {
        Listing::Loaded(gates) => gates.len(),
        other => panic!("{other:?}"),
    });
    let last = format!("jobs-target-gate-{}", gates - 1);
    let within = |cx: &mut TestAppContext| {
        look(cx, handle, |window, _| {
            let (list, button) = (
                window.find("jobs-targets").bounds(),
                window.find(SharedString::from(last.clone())).bounds(),
            );
            button.top() >= list.top() && button.bottom() <= list.bottom()
        })
    };
    assert!(!within(cx), "the fixture's list is longer than its region");
    tab_to(cx, handle, &last);
    cx.run_until_parked();
    assert!(within(cx), "the focused gate is scrolled into view");

    // A refresh finds another gate in front: the focus stays with its gate.
    let other =
        "[[gate]]\nname = \"new\"\ncommand = \"npm\"\nargs = [\"run\", \"validate:first\"]\n";
    let root = temp.path().join("checkout");
    let reread = |cx: &mut TestAppContext, text: String, count: usize| {
        write(&root.join("gates.toml"), &text);
        view.update(cx, |app, cx| app.refresh(cx));
        wait_until(cx, "the changed list", |cx| {
            settled(cx, &view)
                && cx.read(|cx| match view.read(cx).jobs().read(cx).listing() {
                    Listing::Loaded(gates) => gates.len() == count,
                    _ => false,
                })
        });
        cx.run_until_parked();
    };
    tab_to(cx, handle, SECOND);
    reread(cx, format!("{other}{GATES}"), gates + 1);
    assert!(focused(cx, handle, "jobs-target-gate-2"), "still `second`");
    assert!(!focused(cx, handle, SECOND), "which `first` is now");
    reread(cx, GATES.to_string(), gates);
    assert!(focused(cx, handle, SECOND), "and back");

    // The close question: the focus stays on the bar after a choice, and
    // goes to a control that stays when the bar goes.
    slow_step(cx, temp.path(), handle, &view);
    assert!(!close(cx, &view));
    tab_to(cx, handle, "closing-wait");
    look(cx, handle, |window, cx| window.press("enter", cx));
    assert_eq!(closing(cx, &view), Some(Closing::Waiting));
    assert!(focused(cx, handle, "closing-bar"));
    tab_to(cx, handle, "closing-stay");
    look(cx, handle, |window, cx| window.press("enter", cx));
    cx.run_until_parked();
    assert_eq!(shown(cx, handle, "closing-bar"), None);
    assert!(focused(cx, handle, "nav-validation"));

    // A control that stays keeps the focus when the step ends by itself:
    // the operator reading the output is not moved away from it.
    tab_to(cx, handle, "jobs-output");
    view.update(cx, |app, cx| {
        app.jobs().clone().update(cx, |jobs, cx| jobs.cancel(cx));
    });
    wait_until(cx, "the step has ended", |cx| {
        phase(cx, &view) == Phase::Done && settled(cx, &view)
    });
    cx.run_until_parked();
    assert!(focused(cx, handle, "jobs-output"));
    stop(start);
}

// A checkout decides how many gates it defines and how long their text is:
// the list shows the first of them, counts the rest and cuts long text.
#[gpui_kit::test]
fn a_checkout_with_very_many_gates_is_listed_in_part(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let root = project(temp.path());
    // The first gate runs after 60 others, which come next in the list.
    let mut gates = format!(
        "[[gate]]\nname = \"deep\"\ncommand = \"npm\"\nargs = [\"run\", \"validate:first\"]\n\
         depends_on = [{}]\n\n",
        (0..60)
            .map(|index| format!("\"g{index}\""))
            .collect::<Vec<_>>()
            .join(", ")
    );
    for index in 0..GATES_LISTED + 5 {
        gates.push_str(&format!(
            "[[gate]]\nname = \"g{index}\"\ndescription = \"{}\"\ncommand = \"npm\"\n\
             args = [\"run\", \"validate:first\"]\n\n",
            "d".repeat(400)
        ));
    }
    write(&root.join("gates.toml"), &gates);
    let (handle, view) = open_with(cx, root, &start);
    wait_until(cx, "the checkout is loaded", |cx| {
        cx.read(|cx| view.read(cx).state().loaded().is_some())
    });
    click(cx, handle, "nav-validation");
    wait_until(cx, "the gates are listed", |cx| {
        shown(cx, handle, "jobs-listing").is_some_and(|text| text.contains("gates are defined"))
    });
    assert_eq!(
        text_of(cx, handle, "jobs-listing"),
        format!(
            "{} gates are defined in this checkout. The first {GATES_LISTED} are listed.",
            GATES_LISTED + 6
        )
    );
    let jobs = cx.read(|cx| view.read(cx).jobs().clone());
    cx.read(|cx| {
        let jobs = jobs.read(cx);
        let Listing::Loaded(listed) = jobs.listing() else {
            panic!("{:?}", jobs.listing());
        };
        assert_eq!(listed.len(), GATES_LISTED);
        assert_eq!(jobs.unlisted(), 6);
    });
    let last = SharedString::from(format!("jobs-target-gate-{}", GATES_LISTED));
    assert!(look(cx, handle, |window, _| window
        .try_find(last)
        .is_none()));

    // A run of 61 steps draws the 50 rows around the step that is next.
    asked(cx, handle, &view, "jobs-target-gate-0");
    assert_eq!(cx.read(|cx| jobs.read(cx).steps().len()), 61);
    assert_eq!(
        text_of(cx, handle, "jobs-steps-shown"),
        "Steps 1 to 50 of 61 are shown."
    );
    assert!(shown(cx, handle, "jobs-step-49").is_some());
    assert_eq!(shown(cx, handle, "jobs-step-50"), None);
    assert_eq!(ran(temp.path()), "");
    stop(start);
}

// The engine's watch does not cover `gates.toml`, so the list is read again
// each time the surface is shown, a list that could not be read included.
#[gpui_kit::test]
fn an_edit_of_the_definitions_shows_when_the_surface_is_shown_again(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, _view) = opened(cx, temp.path(), &start);
    let gates = temp.path().join("checkout").join("gates.toml");
    let again = |cx: &mut TestAppContext, text: &str, listing: &str| {
        write(&gates, text);
        click(cx, handle, "nav-catalog");
        click(cx, handle, "nav-validation");
        wait_until(cx, "the edit is listed", |cx| {
            shown(cx, handle, "jobs-listing").is_some_and(|text| text.contains(listing))
        });
    };
    again(cx, "[[gate]\n", "The gate definitions cannot be read");
    again(
        cx,
        "[[gate]]\nname = \"only\"\ncommand = \"npm\"\nargs = [\"run\", \"validate:first\"]\n",
        "1 gates are defined",
    );
    assert!(shown(cx, handle, "jobs-target-gate-0").is_some());
    assert_eq!(shown(cx, handle, "jobs-target-gate-1"), None);
    stop(start);
}

// A long question is shown in parts: each is reached before the answer, and
// no kind of warning is hidden behind another.
#[gpui_kit::test]
fn every_part_of_a_long_trust_question_can_be_read(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let root = project(temp.path());
    let mut commands: Vec<String> = (10..50).map(|index| format!("tool{index}")).collect();
    commands.push("node scripts/loads.mjs".into());
    // Longer than a line of the question: its end is shown all the same.
    commands.push(format!("tool {} the-hidden-end", "x".repeat(2500)));
    let package = serde_json::json!({
        "name": "@raishin/vanguard-frontier-agentic",
        "scripts": { "validate": commands.join(" && ") },
    });
    write(&root.join("package.json"), &package.to_string());
    write(
        &root.join("scripts/loads.mjs"),
        "await import(process.argv[2]);\n",
    );
    let (handle, view) = open_with(cx, root, &start);
    wait_until(cx, "the checkout is loaded", |cx| {
        cx.read(|cx| view.read(cx).state().loaded().is_some())
    });
    click(cx, handle, "nav-validation");
    wait_until(cx, "the targets are listed", |cx| {
        shown(cx, handle, FULL).is_some() && settled(cx, &view)
    });
    asked(cx, handle, &view, FULL);
    let lines = |cx: &mut TestAppContext| -> Vec<String> {
        (0..60)
            .filter_map(|index| shown(cx, handle, &format!("jobs-question-{index}")))
            .collect()
    };
    let first = lines(cx);
    assert!(
        first
            .iter()
            .any(|line| line.starts_with("Not listed: ") && line.contains("loads.mjs")),
        "{first:?}"
    );
    let Phase::Question(question) = phase(cx, &view) else {
        unreachable!("asked above")
    };
    let parts = question.parts();
    assert!(parts >= 3, "{question:?}");
    let mut all = first.clone();
    for part in 2..=parts {
        click(cx, handle, "jobs-question-more");
        assert_eq!(
            shown(cx, handle, "jobs-question-part"),
            Some(format!("Part {part} of {parts} is shown."))
        );
        all.extend(lines(cx));
    }
    for warning in &question.uncertainties {
        assert!(all.contains(&format!("Not listed: {warning}")), "{warning}");
    }
    assert!(
        all.iter().any(|line| line.contains("the-hidden-end")),
        "{all:?}"
    );
    click(cx, handle, "jobs-question-more");
    assert_eq!(lines(cx), first, "after the last part the first");
    assert_eq!(ran(temp.path()), "");
    stop(start);
}

// The button of a gate that is not listed any more had the focus: the list
// keeps it (R13.1).
#[gpui_kit::test]
fn a_gate_that_goes_away_passes_its_focus_to_the_list(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    let gates = temp.path().join("checkout").join("gates.toml");
    for (text, listing) in [
        (
            "[[gate]]\nname = \"only\"\ncommand = \"npm\"\nargs = [\"run\", \"validate:first\"]\n",
            "1 gates are defined",
        ),
        ("[[gate]\n", "The gate definitions cannot be read"),
    ] {
        write(&gates, GATES);
        cx.update(|cx| view.update(cx, |app, cx| app.refresh(cx)));
        wait_until(cx, "all gates are listed", |cx| {
            shown(cx, handle, TYPO).is_some()
        });
        tab_to(cx, handle, SECOND);
        write(&gates, text);
        cx.update(|cx| view.update(cx, |app, cx| app.refresh(cx)));
        wait_until(cx, "the new list is shown", |cx| {
            shown(cx, handle, "jobs-listing").is_some_and(|text| text.contains(listing))
        });
        assert!(focused(cx, handle, FULL), "{listing}");
    }
    stop(start);
}

// Output that the operator scrolled up to read stays where it is while the
// step goes on printing, and the newer lines come at the end.
#[gpui_kit::test]
fn output_that_is_being_read_does_not_move(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    // Slower than a frame takes here: the harness draws after every line.
    write(
        &temp.path().join("checkout").join("scripts/slow.mjs"),
        "for (let line = 0; line < 260; line += 1) console.log(\"early \" + line);\n\
         let next = 0;\n\
         setInterval(() => console.log(\"late \" + next++), 300);\n",
    );
    asked(cx, handle, &view, SLOW_GATE);
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    click(cx, handle, "jobs-run");
    wait_until(cx, "the step prints", |cx| {
        output(cx, &view)
            .iter()
            .any(|line| line.starts_with("late"))
    });
    tab_to(cx, handle, "jobs-output");
    look(cx, handle, |window, cx| window.press("home", cx));
    let read = output(cx, &view);
    let note = |cx: &mut TestAppContext| text_of(cx, handle, "jobs-output-note");
    // A few lines' time; each look draws the whole output.
    let waits = (0..100).any(|_| {
        thread::sleep(Duration::from_millis(100));
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        note(cx).contains("newer lines wait below")
    });
    assert!(waits, "newer lines wait: {}", note(cx));
    assert_eq!(output(cx, &view), read, "nothing moves under the reader");
    look(cx, handle, |window, cx| window.press("end", cx));
    assert_ne!(output(cx, &view), read);
    assert!(
        cx.read(|cx| view.read(cx).jobs().read(cx).tail().newer()) == 0,
        "the newer lines joined"
    );

    // The smallest step up of a trackpad leaves the end as well.
    wheel(cx, handle, "jobs-output", &[-0.6]);
    let waits = (0..100).any(|_| {
        thread::sleep(Duration::from_millis(100));
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.run_until_parked();
        note(cx).contains("newer lines wait below")
    });
    assert!(waits, "newer lines wait again: {}", note(cx));
    click(cx, handle, "jobs-cancel");
    wait_until(cx, "the step has ended", |cx| {
        settled(cx, &view) && phase(cx, &view) == Phase::Done
    });
    stop(start);
}

// R14.5: a step that prints without a pause leaves the window usable; above
// all it can be cancelled. Without the pause between two batches the harness
// never gets back here, so a failure is a test that does not end.
#[gpui_kit::test]
fn a_step_that_floods_its_output_can_be_cancelled(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    write(
        &temp.path().join("checkout").join("scripts/slow.mjs"),
        "const many = \"noise\\n\".repeat(2000);\n\
         const print = () => process.stdout.write(many, () => setImmediate(print));\n\
         print();\n",
    );
    asked(cx, handle, &view, SLOW_GATE);
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    click(cx, handle, "jobs-run");
    wait_until(cx, "much was printed", |cx| {
        cx.read(|cx| view.read(cx).jobs().read(cx).tail().forgotten()) > 5_000
    });
    click(cx, handle, "jobs-cancel");
    wait_until(cx, "the step has ended", |cx| {
        settled(cx, &view) && phase(cx, &view) == Phase::Done
    });
    stop(start);
}

/// Wheel steps over the middle of `id`, all before the next frame.
fn wheel(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str, down: &[f32]) {
    let steps = down.iter().map(|down| point(px(0.), px(-down)));
    wheel_by(cx, handle, id, steps.map(ScrollDelta::Pixels).collect());
}

/// One notch of a mouse wheel: it counts in lines, not in pixels.
fn notch(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str, down: f32) {
    let delta = ScrollDelta::Lines(point(0., -3. * down));
    wheel_by(cx, handle, id, vec![delta]);
}

fn wheel_by(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    id: &'static str,
    steps: Vec<ScrollDelta>,
) {
    look(cx, handle, |window, cx| {
        let position = window.find(id).bounds().center();
        window.pointer_move(position, None, cx);
        for delta in steps {
            window.dispatch_event(
                ScrollEvent {
                    position,
                    delta,
                    modifiers: window.modifiers(),
                    ..Default::default()
                }
                .to_platform_input(),
                cx,
            );
        }
        window.render_frame(cx);
    });
}

/// Scroll the surface, by a wheel beside its content, until the middle of `id`
/// is in the middle of the window, or as near as it comes.
fn raise(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) {
    look(cx, handle, |window, cx| {
        let middle = window.find(id).bounds().center().y;
        let wanted = window.viewport_size().height * 0.6;
        wheel_main(window, f32::from(wanted - middle), cx);
    });
}

fn top_of(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> Pixels {
    look(cx, handle, |window, _| window.find(id).bounds().origin.y)
}

// A region that scrolls inside the surface takes the wheel for itself until
// its end; then the surface scrolls on. Both at once moved the lines away
// from under the pointer.
#[gpui_kit::test]
fn the_wheel_moves_the_region_under_it_and_then_the_surface(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    // So low that the surface overflows, and so does the list of gates.
    let low = size(px(1280.), px(480.));
    let (handle, view) = opened_in(cx, temp.path(), &start, low);
    let token = |line: &String| line.starts_with("token ");

    for (region, first) in [
        ("jobs-targets", "jobs-targets-title"),
        ("jobs-question-facts", "jobs-question-0"),
        ("jobs-output", "jobs-line-0"),
    ] {
        match region {
            "jobs-question-facts" => {
                raise(cx, handle, LOUD_GATE);
                asked(cx, handle, &view, LOUD_GATE);
            }
            "jobs-output" => {
                raise(cx, handle, "jobs-trust");
                click(cx, handle, "jobs-trust");
                wait_until(cx, "the step is trusted", |cx| {
                    phase(cx, &view) == Phase::Trusted
                });
                raise(cx, handle, "jobs-run");
                click(cx, handle, "jobs-run");
                wait_until(cx, "the last line arrived", |cx| {
                    phase(cx, &view) == Phase::Done && output(cx, &view).iter().any(token)
                });
                tab_to(cx, handle, region);
                look(cx, handle, |window, cx| window.press("home", cx));
            }
            _ => {}
        }
        raise(cx, handle, region);
        // Off the surface's own end, where the output is.
        look(cx, handle, |window, cx| wheel_main(window, 20., cx));
        // Where the region is, and how far its content is scrolled in it.
        let places = |cx: &mut TestAppContext| {
            let top = top_of(cx, handle, region);
            (top, top - top_of(cx, handle, first))
        };
        // The surface can move both ways, so that it stays is no accident.
        let (top, start) = places(cx);
        look(cx, handle, |window, cx| wheel_main(window, -5., cx));
        assert_eq!(places(cx).0, top - px(5.), "{region}: room below");
        look(cx, handle, |window, cx| wheel_main(window, 5., cx));
        assert_eq!(places(cx), (top, start), "{region}: room above");

        wheel(cx, handle, region, &[20.]);
        assert_eq!(places(cx), (top, start + px(20.)), "{region}: down");
        wheel(cx, handle, region, &[-10.]);
        assert_eq!(places(cx), (top, start + px(10.)), "{region}: up");
        // A slow trackpad: steps of less than a pixel are steps too.
        wheel(cx, handle, region, &[0.4; 20]);
        assert_eq!(places(cx).0, top, "{region}: slowly down");
        wheel(cx, handle, region, &[-0.4; 20]);
        assert_eq!(places(cx).0, top, "{region}: slowly up");
        wheel(cx, handle, region, &[9_000.]);
        let (still, end) = places(cx);
        assert_eq!(still, top, "{region}: the step that reaches the end");
        wheel(cx, handle, region, &[5.]);
        assert_eq!(places(cx), (top - px(5.), end), "{region}: at its end");
        wheel(cx, handle, region, &[-5.]);
        assert_eq!(
            places(cx),
            (top - px(5.), end - px(5.)),
            "{region}: back up, no more than asked"
        );
        wheel(cx, handle, region, &[9_000., -5.]);
        assert_eq!(
            places(cx),
            (top - px(5.), end - px(5.)),
            "{region}: two steps in one frame"
        );
        // A mouse wheel at the region's end.
        wheel(cx, handle, region, &[9_000.]);
        let (top, end) = places(cx);
        notch(cx, handle, region, 1.);
        let (moved, still) = places(cx);
        assert!(moved < top, "{region}: a notch at its end");
        assert_eq!(still, end, "{region}: a notch at its end");
        // And back from there, for the region alone.
        notch(cx, handle, region, -1.);
        assert!(places(cx).1 < end, "{region}: a notch up");
        assert_eq!(places(cx).0, moved, "{region}: a notch up");
        if region == "jobs-question-facts" {
            // The next question is read from its first line.
            for gate in [SLOW_GATE, LOUD_GATE] {
                raise(cx, handle, gate);
                click(cx, handle, gate);
                wait_until(cx, "the next question", |cx| {
                    settled(cx, &view) && matches!(phase(cx, &view), Phase::Question(_))
                });
                let question = cx.read(|cx| view.read(cx).jobs().read(cx).scrolled().0);
                assert_eq!(question, 0., "{gate}: from its first line");
            }
        }
    }

    // Output that fits has no room, so a notch up is the surface's.
    raise(cx, handle, BAD);
    asked(cx, handle, &view, BAD);
    raise(cx, handle, "jobs-trust");
    click(cx, handle, "jobs-trust");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    raise(cx, handle, "jobs-run");
    click(cx, handle, "jobs-run");
    wait_until(cx, "the step has ended", |cx| {
        settled(cx, &view) && phase(cx, &view) == Phase::Done && !output(cx, &view).is_empty()
    });
    raise(cx, handle, "jobs-output");
    let top = top_of(cx, handle, "jobs-output");
    notch(cx, handle, "jobs-output", -1.);
    assert!(top_of(cx, handle, "jobs-output") > top);
    stop(start);
}

/// Whether all of `id` is inside the area that scrolls.
fn in_view(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> bool {
    look(cx, handle, |window, cx| {
        window.render_frame(cx);
        let (area, control) = (main_region(window), window.find(id).bounds());
        control.top() >= area.top() && control.bottom() <= area.bottom()
    })
}

// R13.1: the keyboard alone reaches every action, and what it reaches can be
// seen: GPUI leaves a region where it is when the focus moves out of view.
#[gpui_kit::test]
fn what_the_keyboard_reaches_is_in_view(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let low = size(px(1280.), px(340.));
    let (handle, view) = opened_in(cx, temp.path(), &start, low);
    let reach = |cx: &mut TestAppContext, id: &'static str| {
        tab_to(cx, handle, id);
        assert!(in_view(cx, handle, id), "{id} is in view");
    };
    let press = |cx: &mut TestAppContext, key: &'static str| {
        look(cx, handle, |window, cx| window.press(key, cx));
    };

    reach(cx, LOUD_GATE);
    press(cx, "enter");
    wait_until(cx, "the trust question", |cx| {
        matches!(phase(cx, &view), Phase::Question(_))
    });
    look(cx, handle, |window, cx| wheel_main(window, 9_000., cx));
    assert!(
        !in_view(cx, handle, "jobs-trust"),
        "the window is too high for this test"
    );
    reach(cx, "jobs-question-facts");
    reach(cx, "jobs-trust");
    press(cx, "enter");
    wait_until(cx, "the step is trusted", |cx| {
        phase(cx, &view) == Phase::Trusted
    });
    reach(cx, "jobs-run");
    press(cx, "enter");
    wait_until(cx, "the step has ended", |cx| {
        settled(cx, &view) && phase(cx, &view) == Phase::Done
    });
    reach(cx, "jobs-output");

    // It moves once: the operator can look elsewhere without losing the focus.
    look(cx, handle, |window, cx| wheel_main(window, 9_000., cx));
    assert!(!in_view(cx, handle, "jobs-output"), "scrolled away from it");
    // Around the window, to what is above.
    look(cx, handle, |window, cx| wheel_main(window, -9_000., cx));
    assert!(!in_view(cx, handle, "refresh-catalog"));
    reach(cx, "refresh-catalog");

    // Text that nothing focuses is read with the page keys.
    let top = top_of(cx, handle, "jobs-run-state");
    press(cx, "pagedown");
    let down = top_of(cx, handle, "jobs-run-state");
    assert!(down < top, "{down:?} {top:?}");
    press(cx, "pageup");
    assert_eq!(top_of(cx, handle, "jobs-run-state"), top);

    // A region that the pointer focuses stays where it was pressed.
    raise(cx, handle, SLOW_GATE);
    asked(cx, handle, &view, SLOW_GATE);
    raise(cx, handle, "jobs-trust");
    let facts = "jobs-question-facts";
    assert!(!in_view(cx, handle, facts));
    let at = top_of(cx, handle, facts);
    click(cx, handle, facts);
    assert!(focused(cx, handle, facts));
    assert!(!in_view(cx, handle, facts));
    assert_eq!(top_of(cx, handle, facts), at);
    stop(start);
}

// The last lines of a step say why it failed. A burst longer than the engine's
// queue still ends with them, because the queue is emptied at once. Where a
// busy machine cannot keep up, the output says that lines are missing.
#[gpui_kit::test]
fn the_last_lines_of_a_burst_are_shown(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let temp = tempfile::tempdir().unwrap();
    let start = recorded(temp.path());
    let (handle, view) = opened(cx, temp.path(), &start);
    write(
        &temp.path().join("checkout").join("scripts/loud.mjs"),
        "console.log(\"begin\");\n\
         setTimeout(() => {\n\
           let text = \"\";\n\
           for (let line = 0; line < 3000; line += 1) text += \"error \" + line + \"\\n\";\n\
           process.stdout.write(text + \"3 gates failed\\n\");\n\
           process.stderr.write(\"fatal: see above\\n\");\n\
           process.exitCode = 1;\n\
         }, 300);\n",
    );
    let complete = (0..5).any(|_| {
        click(cx, handle, LOUD_GATE);
        wait_until(cx, "the plan", |cx| {
            settled(cx, &view) && matches!(phase(cx, &view), Phase::Question(_) | Phase::Trusted)
        });
        if matches!(phase(cx, &view), Phase::Question(_)) {
            click(cx, handle, "jobs-trust");
            wait_until(cx, "the step is trusted", |cx| {
                phase(cx, &view) == Phase::Trusted
            });
        }
        click(cx, handle, "jobs-run");
        let last = |cx: &mut TestAppContext| {
            // The two streams are two pipes: each is complete in itself.
            let mut lines = output(cx, &view);
            let fatal = lines.iter().any(|line| line == "fatal: see above");
            lines.retain(|line| line != "fatal: see above");
            fatal
                && lines
                    .windows(2)
                    .any(|pair| pair == ["error 2999", "3 gates failed"])
        };
        let note = |cx: &mut TestAppContext| {
            shown(cx, handle, "jobs-output-note").is_some_and(|note| note.contains("were dropped"))
        };
        wait_until(cx, "the end, or that lines are missing", |cx| {
            settled(cx, &view) && phase(cx, &view) == Phase::Done && (last(cx) || note(cx))
        });
        last(cx)
    });
    assert!(complete, "one run of five is shown to its end");
    stop(start);
}
