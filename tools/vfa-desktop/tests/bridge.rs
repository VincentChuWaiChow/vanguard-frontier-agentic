//! Real engine results through GPUI's test executor, not native-renderer proof.

use std::{path::Path, sync::Arc, thread};

use gpui_kit::{AppContext as _, TestAppContext};
use vfa_desktop::engine_bridge::EngineBridge;
use vfa_tui::{
    engine::{
        contracts::{EngineError, MAX_RETAINED_REQUESTS, ReportCompletion, ShutdownChoice},
        runtime::EngineHost,
    },
    headless::{ReportProducer, ReportRequest},
    models::report::{OutputFormat, ReportType},
};

fn request() -> ReportRequest {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../vfa-tui/tests/fixtures")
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

fn join_off_foreground(host: EngineHost) {
    let foreground = thread::current().id();
    // Outside GPUI callbacks; EngineHost::join itself runs on a real OS worker.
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
        cx.run_until_parked();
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
