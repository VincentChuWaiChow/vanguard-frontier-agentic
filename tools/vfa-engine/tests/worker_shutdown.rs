//! Task 4.7 increment 1 (Windows-first record, D-1..D-9): cooperative scan
//! cancellation, the cancelled-while-running outcome and evidence shutdown.
//!
//! Ordering comes from cancellation checks that count calls, from request
//! phases and from real temporary profiles, never from sleeps. The public API
//! cannot hold a running scan, so the tests that need the worker held use the
//! inline gated probe in `src/engine/runtime.rs`; the host tests here assert
//! only the outcomes allowed for the cancel answer they observed.

use std::cell::Cell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::{Duration, Instant};

use futures_util::FutureExt;
use serde_json::{json, Value};
use tempfile::TempDir;
use vfa_engine::engine::contracts::{
    Cancellation, ReportCompletion, RequestPhase, ShutdownChoice, MAX_RETAINED_REQUESTS,
};
use vfa_engine::engine::evidence::{AuditStatus, EvidenceController, ProbeOutcome};
use vfa_engine::engine::profile::{ProfileError, ProfileOwner, ProfilePaths};
use vfa_engine::engine::runtime::EngineHost;
use vfa_engine::headless::reporter::{all_report_types, ScanCancelled};
use vfa_engine::headless::{ReportProducer, ReportRequest, ReportResult, ReportService};
use vfa_engine::models::report::{OutputFormat, ReportType};
use vfa_engine::persistence::operations::OperationJournal;

const OP: &str = "5b0f3f0e-58d4-4c5e-9a3f-2f6f1b7f9c41";
const SESSION: &str = "a3c1d8e2-6f4b-4a7e-8d2c-1e9f0b3a5c77";
const AT: &str = "2026-12-20T10:00:00Z";
const WORKSPACES: usize = 2;

struct ThreadWake(thread::Thread);

impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn block_on<T>(future: impl Future<Output = T>) -> T {
    let waker = Waker::from(Arc::new(ThreadWake(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

/// The shared fixture catalog plus real workspace directories and the
/// governance policy, so every phase of the scan has something to do.
struct Fixture {
    temp: TempDir,
    root: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        std::fs::create_dir_all(root.join("catalog")).unwrap();
        for name in [
            "agents.json",
            "skills.json",
            "rules.json",
            "mcp-references.json",
            "install-roles.json",
            "asset-integrity.json",
        ] {
            std::fs::copy(
                source.join("catalog").join(name),
                root.join("catalog").join(name),
            )
            .expect("required baseline report input");
        }
        std::fs::copy(source.join("package.json"), root.join("package.json")).unwrap();
        std::fs::copy(
            source.join("governance/policy.toml"),
            root.join("policy.toml"),
        )
        .unwrap();
        let mut registry = String::new();
        for index in 0..WORKSPACES {
            let workspace = temp.path().join(format!("workspace-{index}"));
            std::fs::create_dir_all(&workspace).unwrap();
            registry.push_str(&format!(
                "[[workspace]]\npath = {}\nname = \"workspace-{index}\"\n",
                toml_path(&workspace)
            ));
        }
        std::fs::write(root.join("registry.toml"), registry).unwrap();
        Self { temp, root }
    }

    fn workspace(&self, index: usize) -> PathBuf {
        self.temp.path().join(format!("workspace-{index}"))
    }

    fn request(&self, report_types: Vec<ReportType>) -> ReportRequest {
        ReportRequest {
            catalog_root: self.root.clone(),
            registry_path: self.root.join("registry.toml"),
            policy_path: self.root.join("policy.toml"),
            index_path: self.root.join("never-created-index").join("legacy.sqlite"),
            report_types,
            format: OutputFormat::Json,
            workspace_filter: None,
            allow_empty_policy: false,
            producer: ReportProducer {
                name: "worker-shutdown-fixture".into(),
                version: "fixture-owned-version".into(),
            },
        }
    }
}

fn toml_path(path: &Path) -> String {
    let text = path
        .to_str()
        .unwrap_or_else(|| panic!("fixture path {path:?} is not UTF-8; TOML cannot hold it"));
    toml::Value::String(text.to_owned()).to_string()
}

/// Everything a report carries except its observation time.
fn observed(report: &ReportResult) -> Value {
    let mut payload = report.payload.clone();
    assert!(payload["timestamp"].is_string(), "observed report time");
    payload["timestamp"] = json!("<observed-time>");
    json!({
        "payload": payload,
        "exit_code": report.exit_code,
        "diagnostics": report.diagnostics,
        "quality": format!("{:?}", report.quality),
        "workspaces": format!("{:?}", report.provenance.workspaces),
        "scans": serde_json::to_value(&report.scans).unwrap(),
    })
}

#[test]
fn scan_stops_at_the_next_check_after_cancel() {
    let fixture = Fixture::new();
    let request = fixture.request(vec![ReportType::All]);
    // After the catalog load, before the scan, before each workspace's scan
    // and before each report-type section.
    let expected_checks = 2 + WORKSPACES + all_report_types().len();

    let calls = Cell::new(0usize);
    let full = ReportService::generate_cancellable(&request, &|| {
        calls.set(calls.get() + 1);
        false
    })
    .expect("a check that never cancels yields the full report");
    assert_eq!(calls.get(), expected_checks);
    assert_eq!(full.provenance.workspaces.len(), WORKSPACES);
    assert_eq!(
        observed(&full),
        observed(&ReportService::generate(&request))
    );

    for cancel_at in 1..=expected_checks {
        let calls = Cell::new(0usize);
        let cancelled = Cell::new(false);
        let result = ReportService::generate_cancellable(&request, &|| {
            assert!(
                !cancelled.get(),
                "check called again after it returned true (cancel at {cancel_at})"
            );
            calls.set(calls.get() + 1);
            cancelled.set(calls.get() >= cancel_at);
            cancelled.get()
        });
        assert!(
            matches!(result, Err(ScanCancelled)),
            "cancel at check {cancel_at} must not present a report"
        );
        assert_eq!(calls.get(), cancel_at, "stopped at the next check");
    }
}

/// The checks are numbered in call order: the first follows the catalog
/// load, the second precedes the scan, the third precedes the first
/// workspace's scan.
const AFTER_CATALOG_LOAD: usize = 1;
const BEFORE_FIRST_WORKSPACE_SCAN: usize = 3;

/// A check that never cancels but runs `change` at check number `at`, so a
/// test can see which work a check separates.
fn generate_changing_at(request: &ReportRequest, at: usize, change: impl Fn()) -> ReportResult {
    let calls = Cell::new(0usize);
    ReportService::generate_cancellable(request, &|| {
        calls.set(calls.get() + 1);
        if calls.get() == at {
            change();
        }
        false
    })
    .expect("a check that never cancels yields the full report")
}

/// Asset ids that the scan of `workspace` observed.
fn installed(report: &ReportResult, workspace: &Path) -> Vec<String> {
    let name = workspace.file_name();
    let scan = report
        .scans
        .iter()
        .find(|scan| scan.workspace.file_name() == name)
        .unwrap_or_else(|| panic!("{workspace:?} was scanned"));
    scan.assets
        .iter()
        .map(|asset| asset.asset_id.clone())
        .collect()
}

#[test]
fn the_first_check_follows_the_catalog_load() {
    let fixture = Fixture::new();
    let request = fixture.request(vec![ReportType::All]);
    let baseline = observed(&ReportService::generate(&request));
    let catalog = fixture.root.join("catalog");
    let changed = generate_changing_at(&request, AFTER_CATALOG_LOAD, || {
        std::fs::remove_file(catalog.join("agents.json")).unwrap();
        std::fs::write(catalog.join("skills.json"), "not a catalog").unwrap();
    });
    assert_eq!(
        observed(&changed),
        baseline,
        "the catalog was read after the first check"
    );
    // A load after the change does see it, so the comparison is not vacuous.
    assert_ne!(observed(&ReportService::generate(&request)), baseline);
}

#[test]
fn a_workspace_check_precedes_that_workspace_scan() {
    let fixture = Fixture::new();
    let request = fixture.request(vec![ReportType::All]);
    let workspace = fixture.workspace(0);
    let baseline = ReportService::generate(&request);
    assert_eq!(
        baseline.scans[0].workspace.file_name(),
        workspace.file_name(),
        "workspace-0 is scanned first"
    );
    assert!(installed(&baseline, &workspace).is_empty());
    let agents = workspace.join(".claude").join("agents");
    let changed = generate_changing_at(&request, BEFORE_FIRST_WORKSPACE_SCAN, || {
        std::fs::create_dir_all(&agents).unwrap();
        std::fs::write(
            agents.join("aws-iam-review-agent.md"),
            "# VFA-EXPORT: {\"id\":\"aws-iam-review-agent\",\"version\":\"0.1.0\"}\n# AWS IAM Review Agent\n",
        )
        .unwrap();
    });
    let assets = installed(&changed, &workspace);
    assert!(
        assets.iter().any(|id| id.contains("aws-iam-review-agent")),
        "an asset added at the check before workspace-0's scan is in its scan: {assets:?}"
    );
}

/// Public API only: the scan is not held, so the cancel lands wherever the
/// scan is once it left the queue, and only the outcome allowed for the
/// observed answer may follow. The ordering itself (cancelled outcome only
/// after the worker exited) is proven by the gated tests in `runtime.rs`.
#[test]
fn public_cancel_of_a_started_scan_publishes_only_an_allowed_outcome() {
    let fixture = Fixture::new();
    let (host, client) = EngineHost::start().unwrap();
    let ticket = client
        .build_report(fixture.request(vec![ReportType::All]))
        .unwrap();
    let id = ticket.id();
    // Phase reads are atomic; bounded, so a scan that never starts fails here.
    let deadline = Instant::now() + Duration::from_secs(30);
    let answer = loop {
        match client.phase(id).unwrap() {
            RequestPhase::Queued => {
                assert!(Instant::now() < deadline, "the scan never left the queue");
                thread::yield_now();
            }
            _ => break client.cancel(id).unwrap(),
        }
    };
    let outcome = block_on(ticket.wait()).unwrap();
    match (answer, &outcome.completion) {
        (Cancellation::RequestedForStartedWork, ReportCompletion::CancelledWhileRunning)
        | (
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
        (answer, completion) => panic!("{answer:?} answered, then {completion:?} published"),
    }
    assert_eq!(client.phase(id).unwrap(), RequestPhase::Terminal);
    block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
    host.join().unwrap();
}

#[test]
fn shutdown_ack_follows_writer_drain_and_owner_release() {
    let temp = tempfile::tempdir().unwrap();
    let paths = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
    // The journal writer holds the only owner reference from here on.
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    let mut controller =
        EvidenceController::new(OperationJournal::open(owner).unwrap(), SESSION).unwrap();
    while !controller.recover_step(AT).unwrap() {}
    let probe = controller
        .run_probe(OP, AT, || ProbeOutcome {
            succeeded: true,
            observed_at: AT.into(),
        })
        .unwrap();
    let AuditStatus::Committed(terminal) = probe.audit.clone() else {
        panic!("terminal evidence committed before hand-over: {probe:?}");
    };
    assert!(controller.pending().is_none());

    let fixture = Fixture::new();
    let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
    // The host serves reports while it owns the controller and its profile.
    let report = block_on(
        client
            .build_report(fixture.request(vec![ReportType::Summary]))
            .unwrap()
            .wait(),
    )
    .unwrap();
    assert!(matches!(
        report.completion,
        ReportCompletion::Report {
            cancellation_requested: false,
            ..
        }
    ));
    assert!(matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(ProfileError::Busy { .. })
    ));

    block_on(client.request_shutdown(ShutdownChoice::Wait).wait()).unwrap();
    // At the acknowledgment the writer is joined and the lock released: no
    // retry, no wait for the std host thread.
    let owner = Arc::new(
        ProfileOwner::acquire(paths.clone()).expect("profile reacquired at the acknowledgment"),
    );
    let reopened = EvidenceController::new(OperationJournal::open(owner.clone()).unwrap(), SESSION)
        .expect("evidence authority released at the acknowledgment");
    reopened.close().unwrap();
    let journal = OperationJournal::open(owner).unwrap();
    let start = journal
        .event(OP, 1)
        .unwrap()
        .expect("admitted start evidence");
    let end = journal
        .event(OP, 2)
        .unwrap()
        .expect("admitted terminal evidence");
    assert_eq!(start.receipt, probe.start);
    assert_eq!(end.receipt, terminal);
    assert_eq!(
        journal.operation(OP).unwrap().unwrap().last_event_id,
        terminal.event_id
    );
    journal.close().unwrap();
    host.join().unwrap();
}

#[test]
fn saturated_cancel_shutdown_never_acks_before_worker_exit() {
    let fixture = Fixture::new();
    let (host, client) = EngineHost::start().unwrap();
    let mut ids = Vec::new();
    for _ in 0..MAX_RETAINED_REQUESTS {
        let ticket = client
            .build_report(fixture.request(vec![ReportType::All]))
            .unwrap();
        ids.push(ticket.id());
    }
    assert!(client
        .build_report(fixture.request(vec![ReportType::Summary]))
        .is_err());
    let stopped = client.request_shutdown(ShutdownChoice::Cancel);
    // A dropped observer future is neither cancellation nor cleanup proof.
    let _ = client.observe(ids[0]).unwrap().wait().now_or_never();
    block_on(stopped.wait()).unwrap();
    for id in &ids {
        assert_eq!(client.phase(*id).unwrap(), RequestPhase::Terminal);
        let outcome = client
            .outcome(*id)
            .unwrap()
            .expect("terminal at the acknowledgment");
        assert!(
            matches!(
                outcome.completion,
                ReportCompletion::CancelledBeforeStart
                    | ReportCompletion::CancelledWhileRunning
                    | ReportCompletion::Report { .. }
            ),
            "request {id} published {:?}",
            outcome.completion
        );
    }
    host.join().unwrap();
}
