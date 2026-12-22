//! Real engine results through GPUI's test executor, not native-renderer proof.

use std::{
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
    thread,
    time::Duration,
};

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, TestAppContext, WindowBounds, WindowOptions, px,
    size,
};
use vfa_desktop::app::open_desktop_with_engine;
use vfa_desktop::engine_bridge::EngineBridge;
use vfa_engine::{
    engine::{
        contracts::{
            Cancellation, EngineError, MAX_RETAINED_REQUESTS, ReportCompletion, ReportOutcome,
            RequestPhase, ShutdownChoice, SourceWatchStatus,
        },
        operations::ProcessTerminal,
        runtime::EngineHost,
    },
    headless::{ReportProducer, ReportRequest},
    models::report::{OutputFormat, ReportType},
    subprocess::{
        bounded::{OutputProtocol, StopReason},
        program::ProgramSpec,
    },
};

// TUI owns this source's edition-2021 formatting; Desktop uses edition 2024.
#[rustfmt::skip]
#[path = "../../vfa-engine/tests/support/fixture_dir.rs"]
mod fixture_dir;

const LONG: Duration = Duration::from_secs(60);

fn request() -> ReportRequest {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../vfa-engine/tests/fixtures")
        .canonicalize()
        .unwrap();
    ReportRequest {
        catalog_root: root.clone(),
        registry_path: root.join("not-configured-registry.toml"),
        policy_path: root.join("not-configured-policy.toml"),
        index_path: root.join("never-created-index.sqlite"),
        report_types: vec![ReportType::Summary],
        format: OutputFormat::Json,
        workspace_filter: None,
        allow_empty_policy: false,
        producer: ReportProducer {
            name: "foreground-bridge-test".into(),
            version: "fixture".into(),
        },
    }
}

/// The engine's own helper source, compiled once per digest like its lifecycle tests.
fn helper() -> &'static Path {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER.get_or_init(|| {
        fixture_dir::compiled_helper(
            "output-budget",
            "output-helper",
            "vfa_output_helper",
            include_str!("../../vfa-engine/tests/support/process_helper.rs"),
        )
    })
}

/// The helper's fixture directory is the cwd: only modes that write nothing.
fn spec(args: &[&str]) -> ProgramSpec {
    let helper = helper();
    ProgramSpec::resolve(
        helper,
        args.iter().map(Into::into).collect(),
        helper.parent().unwrap(),
        vec![],
    )
    .unwrap()
}

fn process(outcome: &ReportOutcome) -> (ProcessTerminal, bool) {
    match &outcome.completion {
        ReportCompletion::Process {
            terminal,
            cancellation_requested,
            ..
        } => (*terminal, *cancellation_requested),
        other => panic!("expected a process outcome, got {other:?}"),
    }
}

/// The engine thread wakes each subscriber in turn; bound the wait for foreground delivery.
fn await_delivery(cx: &mut TestAppContext, delivered: impl Fn(&App) -> bool) {
    for _ in 0..1000 {
        cx.run_until_parked();
        if cx.update(|cx| delivered(cx)) {
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("the outcome must reach the foreground within the bound");
}

fn join_off_foreground(host: EngineHost) {
    let foreground = thread::current().id();
    // Called outside GPUI callbacks. EngineHost::join runs on a real OS worker, but this
    // thread still blocks on the wrapper's join: callers await the ShutdownTicket first, so
    // only thread exit remains: a host thread that never exits would hang the test, not fail it.
    thread::spawn(move || {
        assert_ne!(thread::current().id(), foreground);
        host.join().unwrap();
    })
    .join()
    .unwrap();
}

#[gpui_kit::test]
async fn owned_reports_reach_foreground_and_release_explicitly(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    for _ in 0..2 {
        let input = request();
        let id = bridge
            .update(cx, |bridge, cx| bridge.build_report(input.clone(), cx))
            .unwrap();
        let retained = client.observe(id).unwrap().wait().await.unwrap();
        await_delivery(cx, |cx| bridge.read(cx).outcome(id).is_some());
        cx.update(|cx| {
            let delivered = bridge.read(cx).outcome(id).unwrap().as_ref().unwrap();
            assert!(Arc::ptr_eq(delivered, &retained));
            let ReportCompletion::Report { report, .. } = &delivered.completion else {
                panic!("expected the existing report service's actual result");
            };
            assert_eq!(report.producer, input.producer);
            assert_eq!(report.provenance.catalog_root, input.catalog_root);
            assert!(!input.index_path.exists());
        });
        bridge.update(cx, |bridge, _| bridge.release(id)).unwrap();
        assert!(
            matches!(client.outcome(id), Err(EngineError::UnknownRequest(found)) if found == id)
        );
        assert!(cx.update(|cx| bridge.read(cx).outcome(id).is_none()));
        assert!(matches!(
            bridge.update(cx, |bridge, cx| bridge.observe(id, cx)),
            Err(EngineError::UnknownRequest(found)) if found == id
        ));
    }
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

#[gpui_kit::test]
async fn saturated_bridge_keeps_control_and_shutdown_available(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let mut ids = Vec::new();
    for _ in 0..MAX_RETAINED_REQUESTS {
        ids.push(
            bridge
                .update(cx, |bridge, cx| bridge.build_report(request(), cx))
                .unwrap(),
        );
    }
    assert!(matches!(
        bridge.update(cx, |bridge, cx| bridge.build_report(request(), cx)),
        Err(EngineError::Busy)
    ));
    bridge
        .update(cx, |bridge, cx| bridge.observe(ids[0], cx))
        .expect("an existing subscription is idempotent even at capacity");
    assert!(matches!(
        bridge.update(cx, |bridge, _| bridge.release(ids[0])),
        Err(EngineError::NotTerminal(_))
    ));
    // Cancel is not an ordinary admission and never returns Busy here.
    bridge
        .update(cx, |bridge, _| bridge.cancel(ids[0]))
        .unwrap();
    let stopped = cx.update(|cx| bridge.read(cx).request_shutdown(ShutdownChoice::Cancel));
    stopped.wait().await.unwrap();
    cx.run_until_parked();
    for id in ids {
        assert!(cx.update(|cx| bridge.read(cx).outcome(id).unwrap().is_ok()));
        bridge.update(cx, |bridge, _| bridge.release(id)).unwrap();
    }
    assert!(matches!(
        bridge.update(cx, |bridge, cx| bridge.build_report(request(), cx)),
        Err(EngineError::Stopped)
    ));
    join_off_foreground(host);
}

#[gpui_kit::test]
async fn release_after_another_holder_released_frees_the_local_slot(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let first = cx.new(|_| EngineBridge::new(client.clone()));
    let second = cx.new(|_| EngineBridge::new(client.clone()));
    let id = first
        .update(cx, |bridge, cx| bridge.build_report(request(), cx))
        .unwrap();
    second
        .update(cx, |bridge, cx| bridge.observe(id, cx))
        .unwrap();
    client.observe(id).unwrap().wait().await.unwrap();
    await_delivery(cx, |cx| {
        first.read(cx).outcome(id).is_some() && second.read(cx).outcome(id).is_some()
    });
    first.update(cx, |bridge, _| bridge.release(id)).unwrap();
    // The engine already forgot the id; the second holder's entry must not stay stuck.
    second.update(cx, |bridge, _| bridge.release(id)).unwrap();
    assert!(cx.update(|cx| second.read(cx).outcome(id).is_none()));
    assert!(matches!(
        second.update(cx, |bridge, cx| bridge.observe(id, cx)),
        Err(EngineError::UnknownRequest(found)) if found == id
    ));
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

#[gpui_kit::test]
async fn dropped_view_loses_only_subscription_not_engine_outcome(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let id = bridge
        .update(cx, |bridge, cx| bridge.build_report(request(), cx))
        .unwrap();
    let weak = bridge.downgrade();
    drop(bridge);
    cx.update(|_| {});
    assert!(
        weak.upgrade().is_none(),
        "retained tasks must not keep their entity alive"
    );
    let retained = client.observe(id).unwrap().wait().await.unwrap();
    let replacement = cx.new(|_| EngineBridge::new(client.clone()));
    replacement
        .update(cx, |bridge, cx| bridge.observe(id, cx))
        .unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        assert!(Arc::ptr_eq(
            replacement.read(cx).outcome(id).unwrap().as_ref().unwrap(),
            &retained
        ));
    });
    replacement
        .update(cx, |bridge, _| bridge.release(id))
        .unwrap();
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

#[gpui_kit::test]
async fn process_outcome_reaches_foreground_and_releases_its_slot(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let (id, output) = bridge
        .update(cx, |bridge, cx| {
            bridge.start_process(spec(&["exit", "7"]), LONG, OutputProtocol::Text, cx)
        })
        .unwrap();
    assert!(output.streams().await.is_some(), "the helper launched");
    let retained = client.observe(id).unwrap().wait().await.unwrap();
    await_delivery(cx, |cx| bridge.read(cx).outcome(id).is_some());
    cx.update(|cx| {
        let delivered = bridge.read(cx).outcome(id).unwrap().as_ref().unwrap();
        assert!(Arc::ptr_eq(delivered, &retained));
        assert_eq!(
            process(delivered),
            (ProcessTerminal::Exited { code: Some(7) }, false)
        );
    });
    assert_eq!(
        cx.update(|cx| bridge.read(cx).phase(id)),
        Ok(RequestPhase::Terminal)
    );
    bridge.update(cx, |bridge, _| bridge.release(id)).unwrap();
    assert!(matches!(client.outcome(id), Err(EngineError::UnknownRequest(found)) if found == id));
    assert!(cx.update(|cx| bridge.read(cx).outcome(id).is_none()));
    assert_eq!(
        cx.update(|cx| bridge.read(cx).phase(id)),
        Err(EngineError::UnknownRequest(id))
    );
    assert!(matches!(
        bridge.update(cx, |bridge, cx| bridge.observe(id, cx)),
        Err(EngineError::UnknownRequest(found)) if found == id
    ));
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

#[gpui_kit::test]
async fn bridge_cancel_of_a_held_process_delivers_one_stop(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let (id, output) = bridge
        .update(cx, |bridge, cx| {
            bridge.start_process(
                spec(&["output-hold", "60000"]),
                LONG,
                OutputProtocol::Text,
                cx,
            )
        })
        .unwrap();
    // The delivered streams prove the launch happened before the cancel.
    assert!(output.streams().await.is_some(), "the held helper launched");
    assert_eq!(
        cx.update(|cx| bridge.read(cx).phase(id)),
        Ok(RequestPhase::Running)
    );
    assert_eq!(
        bridge.update(cx, |bridge, _| bridge.cancel(id)),
        Ok(Cancellation::RequestedForStartedWork)
    );
    let retained = client.observe(id).unwrap().wait().await.unwrap();
    await_delivery(cx, |cx| bridge.read(cx).outcome(id).is_some());
    let stopped = if cfg!(windows) {
        ProcessTerminal::Stopped {
            reason: StopReason::Requested,
        }
    } else {
        // Unix never verifies descendant cleanup before task 2.2 (D-4).
        ProcessTerminal::CleanupUnverified {
            reason: Some(StopReason::Requested),
        }
    };
    cx.update(|cx| {
        let delivered = bridge.read(cx).outcome(id).unwrap().as_ref().unwrap();
        assert!(Arc::ptr_eq(delivered, &retained));
        assert_eq!(process(delivered), (stopped, true));
    });
    assert_eq!(
        cx.update(|cx| bridge.read(cx).phase(id)),
        Ok(RequestPhase::Terminal)
    );
    assert_eq!(
        bridge.update(cx, |bridge, _| bridge.cancel(id)),
        Ok(Cancellation::AlreadyTerminal)
    );
    bridge.update(cx, |bridge, _| bridge.release(id)).unwrap();
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

/// The bridge's own cap bounds its delivered-but-unreleased entries even when
/// another holder already released them at the engine, whose registry is then
/// empty: only the local check can refuse the next admission.
#[gpui_kit::test]
async fn local_retention_cap_holds_after_engine_side_release(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let mut ids = Vec::new();
    for _ in 0..MAX_RETAINED_REQUESTS {
        ids.push(
            bridge
                .update(cx, |bridge, cx| bridge.build_report(request(), cx))
                .unwrap(),
        );
    }
    for &id in &ids {
        await_delivery(cx, |cx| bridge.read(cx).outcome(id).is_some());
        client.release(id).unwrap();
    }
    assert!(matches!(
        bridge.update(cx, |bridge, cx| bridge.start_process(
            spec(&["exit", "0"]),
            LONG,
            OutputProtocol::Text,
            cx
        )),
        Err(EngineError::Busy)
    ));
    assert!(matches!(
        bridge.update(cx, |bridge, cx| bridge.build_report(request(), cx)),
        Err(EngineError::Busy)
    ));
    // Releasing a delivered entry frees exactly its local slot.
    bridge
        .update(cx, |bridge, _| bridge.release(ids[0]))
        .unwrap();
    let (id, output) = bridge
        .update(cx, |bridge, cx| {
            bridge.start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text, cx)
        })
        .unwrap();
    assert!(output.streams().await.is_some());
    await_delivery(cx, |cx| bridge.read(cx).outcome(id).is_some());
    cx.update(|cx| {
        let delivered = bridge.read(cx).outcome(id).unwrap().as_ref().unwrap();
        assert_eq!(
            process(delivered),
            (ProcessTerminal::Exited { code: Some(0) }, false)
        );
    });
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

/// Task 4.7 increment 2: a foreground cancel of a real scan, then the
/// acknowledgment. The public API cannot hold a scan running, so each attempt
/// cancels once the engine reports the scan started and accepts only the
/// (answer, outcome) pairs the engine allows. At least one attempt must
/// deliver the cancelled-while-running outcome; the engine's inline gated
/// probe, not this test, is what forces that branch deterministically.
#[gpui_kit::test]
async fn foreground_cancel_of_a_running_scan_delivers_then_acknowledges(cx: &mut TestAppContext) {
    const ATTEMPTS: usize = 25;
    cx.executor().allow_parking();
    let (host, client) = EngineHost::start().unwrap();
    let bridge = cx.new(|_| EngineBridge::new(client.clone()));
    let mut cancelled_while_running = 0;
    for _ in 0..ATTEMPTS {
        let mut input = request();
        input.report_types = vec![ReportType::All];
        let id = bridge
            .update(cx, |bridge, cx| bridge.build_report(input, cx))
            .unwrap();
        // Bounded, so a scan that never leaves the queue fails here, not by hanging.
        let deadline = std::time::Instant::now() + LONG;
        let answer = loop {
            match cx.update(|cx| bridge.read(cx).phase(id)).unwrap() {
                RequestPhase::Queued => {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "the scan never left the queue"
                    );
                    thread::yield_now();
                }
                _ => break cx.update(|cx| bridge.read(cx).cancel(id)).unwrap(),
            }
        };
        await_delivery(cx, |cx| bridge.read(cx).outcome(id).is_some());
        let completion = cx.update(|cx| {
            let delivered = bridge.read(cx).outcome(id).unwrap().as_ref().unwrap();
            let retained = client.outcome(id).unwrap().unwrap();
            assert!(
                Arc::ptr_eq(delivered, &retained),
                "the bridge mapped the outcome"
            );
            delivered.clone()
        });
        match (answer, &completion.completion) {
            (Cancellation::RequestedForStartedWork, ReportCompletion::CancelledWhileRunning) => {
                cancelled_while_running += 1;
            }
            (
                Cancellation::RequestedForStartedWork,
                ReportCompletion::Report {
                    cancellation_requested: true,
                    ..
                },
            )
            | (
                Cancellation::AlreadyTerminal,
                ReportCompletion::Report {
                    cancellation_requested: false,
                    ..
                },
            ) => {}
            (answer, completion) => panic!("{answer:?} answered, then {completion:?} delivered"),
        }
        assert_eq!(client.phase(id).unwrap(), RequestPhase::Terminal);
        bridge.update(cx, |bridge, _| bridge.release(id)).unwrap();
    }
    eprintln!("increment 2: cancelled while running in {cancelled_while_running} of {ATTEMPTS}");
    assert!(
        cancelled_while_running > 0,
        "no attempt delivered the cancelled-while-running outcome"
    );
    // The worker returned before each publish, so the Wait acknowledgment
    // has no running scan left to wait for and must succeed.
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    join_off_foreground(host);
}

/// A valid checkout: the engine's compatibility fixture under a temporary path.
fn watched_checkout(temp: &Path) -> PathBuf {
    fn copy(source: &Path, target: &Path) {
        std::fs::create_dir_all(target).unwrap();
        for entry in std::fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            let to = target.join(entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &to);
            } else {
                std::fs::copy(entry.path(), to).unwrap();
            }
        }
    }
    let root = temp.join("watched checkout");
    copy(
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

fn label(cx: &mut TestAppContext, handle: AnyWindowHandle, id: &'static str) -> Option<String> {
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window
            .try_find(id)
            .and_then(|element| element.label().map(str::to_string))
    })
    .unwrap()
}

/// End to end on a real host and real file notifications: an edit of the
/// watched checkout reaches the Desktop with no click, and a Wait shutdown
/// ends the source feed before it is acknowledged.
#[gpui_kit::test]
async fn a_catalog_edit_refreshes_the_desktop_with_no_click(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    cx.update(gpui_kit::init);
    let temp = tempfile::tempdir().unwrap();
    let root = watched_checkout(temp.path());
    let (host, client) = EngineHost::start().unwrap();
    let (handle, view) = cx.update(|cx| {
        let bounds = Bounds::centered(None, size(px(1280.), px(800.)), cx);
        open_desktop_with_engine(
            cx,
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            Some(root.clone()),
            Ok(client.clone()),
        )
        .unwrap()
    });
    let mut armed = false;
    for _ in 0..2000 {
        cx.run_until_parked();
        armed = label(cx, handle, "auto-refresh").as_deref() == Some("Automatic refresh: on")
            && !cx.read(|cx| view.read(cx).is_refreshing());
        if armed {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(armed, "the loaded checkout is watched within 10 s");
    let before = cx.read(|cx| view.read(cx).state().loaded().unwrap().revision());

    let agents = root.join("catalog").join("agents.json");
    let mut value: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&agents).unwrap()).unwrap();
    let mut extra = value[0].clone();
    extra["id"] = "delta-agent".into();
    value.as_array_mut().unwrap().push(extra);
    std::fs::write(&agents, serde_json::to_vec_pretty(&value).unwrap()).unwrap();
    // No click: only the host's notification can refresh it.
    await_delivery(cx, |cx| {
        let app = view.read(cx);
        !app.is_refreshing() && app.state().loaded().unwrap().revision() != before
    });
    assert!(cx.read(|cx| {
        view.read(cx)
            .browser()
            .rows()
            .iter()
            .any(|row| row.id == "delta-agent")
    }));
    assert_eq!(
        label(cx, handle, "refresh-note").as_deref(),
        Some("Refreshed automatically: the catalog changed.")
    );

    let mut feed = client.source_changes();
    let last = feed.next().await.unwrap();
    assert_eq!(last.status, SourceWatchStatus::Armed);
    client
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .await
        .unwrap();
    // The supervisor returned before the acknowledgement: the feed ends.
    while let Some(state) = feed.next().await {
        assert_eq!(
            state.status,
            SourceWatchStatus::Idle,
            "only Idle after stop"
        );
    }
    assert_eq!(
        client.watch_source(last.context.unwrap()),
        Err(EngineError::Stopped)
    );
    join_off_foreground(host);
}
