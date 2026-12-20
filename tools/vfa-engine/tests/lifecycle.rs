//! Task 2.6 increment 1 (Windows-first): process operations through the
//! persistent engine host. Real helper processes and event ordering only; no
//! sleep is used as synchronization. On Unix every stop maps to
//! `CleanupUnverified` until task 2.2 lands (decision D-4), asserted per OS.
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use futures_util::FutureExt;
use tokio::sync::mpsc::Receiver;
use vfa_engine::engine::contracts::{
    Cancellation, EngineError, ReportCompletion, ReportOutcome, RequestPhase, ShutdownChoice,
};
use vfa_engine::engine::operations::{ProcessOutput, ProcessTerminal};
use vfa_engine::engine::runtime::{EngineClient, EngineHost, ReportTicket};
use vfa_engine::subprocess::bounded::{OutputProtocol, OutputRecord, StopReason};
use vfa_engine::subprocess::program::ProgramSpec;

#[path = "support/fixture_dir.rs"]
mod fixture_dir;
#[cfg(windows)]
#[path = "support/windows_process.rs"]
mod windows_process;

/// Upper bound for any single awaited event; a hang fails instead of stalling.
const BOUND: Duration = Duration::from_secs(15);
/// R14.4: cancel-to-terminal.
const CANCEL_TO_TERMINAL: Duration = Duration::from_secs(10);
const LONG: Duration = Duration::from_secs(60);

/// Same group, name and source as tests/output_budget.rs, so both share one
/// compiled helper.
fn helper() -> &'static Path {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER.get_or_init(|| {
        fixture_dir::compiled_helper(
            "output-budget",
            "output-helper",
            "vfa_output_helper",
            include_str!("support/process_helper.rs"),
        )
    })
}

fn spec_in(cwd: &Path, args: &[&str]) -> ProgramSpec {
    ProgramSpec::resolve(helper(), args.iter().map(Into::into).collect(), cwd, vec![]).unwrap()
}

/// The shared fixture directory is the cwd: only modes that write nothing.
fn spec(args: &[&str]) -> ProgramSpec {
    spec_in(helper().parent().unwrap(), args)
}

fn start(
    client: &EngineClient,
    spec: ProgramSpec,
    timeout: Duration,
) -> (ReportTicket, ProcessOutput) {
    client
        .start_process(spec, timeout, OutputProtocol::Text)
        .unwrap()
}

/// What an engine stop publishes: Windows verifies the job stop; Unix never
/// verifies descendant cleanup before task 2.2 (D-4).
fn stopped(reason: StopReason) -> ProcessTerminal {
    if cfg!(windows) {
        ProcessTerminal::Stopped { reason }
    } else {
        ProcessTerminal::CleanupUnverified {
            reason: Some(reason),
        }
    }
}

async fn outcome(ticket: ReportTicket) -> Arc<ReportOutcome> {
    tokio::time::timeout(BOUND, ticket.wait())
        .await
        .expect("a bounded terminal outcome")
        .unwrap()
}

async fn streams(
    output: ProcessOutput,
) -> Option<(Receiver<OutputRecord>, Receiver<OutputRecord>)> {
    tokio::time::timeout(BOUND, output.streams())
        .await
        .expect("launch is decided within the bound")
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

async fn next_text(receiver: &mut Receiver<OutputRecord>) -> String {
    tokio::time::timeout(BOUND, receiver.recv())
        .await
        .expect("the helper's record arrives")
        .expect("an open record stream")
        .text()
        .to_owned()
}

/// The stream senders belong to the supervisor, which `wait()` joins before
/// the engine publishes. A stop outcome that leaves a stream open was
/// published before the reap it claims.
fn assert_streams_closed(streams: [&mut Receiver<OutputRecord>; 2]) {
    for receiver in streams {
        loop {
            match receiver.try_recv() {
                Ok(_) => continue,
                Err(error) => {
                    assert_eq!(
                        error,
                        tokio::sync::mpsc::error::TryRecvError::Disconnected,
                        "the supervisor must have finished before the outcome"
                    );
                    break;
                }
            }
        }
    }
}

async fn stop_host(host: EngineHost) {
    tokio::time::timeout(BOUND, host.request_shutdown(ShutdownChoice::Wait).wait())
        .await
        .expect("bounded shutdown")
        .unwrap();
    host.join().unwrap();
}

/// A descendant of an `output-descendant` root, observed as started through
/// the delivered record streams, never by sleeping.
struct Descendant {
    #[cfg(windows)]
    process: std::os::windows::io::OwnedHandle,
}

impl Descendant {
    async fn started(out: &mut Receiver<OutputRecord>, err: &mut Receiver<OutputRecord>) -> Self {
        // Windows reports the pid on stderr before `descendant-started`; the
        // handle is opened while the descendant still holds.
        #[cfg(windows)]
        let process = windows_process::open_reported_descendant(err, OutputRecord::text).await;
        #[cfg(not(windows))]
        let _ = err;
        assert_eq!(next_text(out).await, "descendant-started");
        Self {
            #[cfg(windows)]
            process,
        }
    }

    /// Windows: the job was observed empty before the outcome was published,
    /// so the descendant has already exited (zero wait). Unix has no
    /// verified descendant cleanup before 2.2, so nothing is claimed there.
    fn assert_reaped(&self) {
        #[cfg(windows)]
        assert!(
            windows_process::exited_within(&self.process, Duration::ZERO),
            "the descendant must be gone before the outcome is published"
        );
    }
}

#[tokio::test]
async fn prelaunch_cancellation_spawns_nothing() {
    let (host, client) = EngineHost::start().unwrap();
    let (first, first_output) = start(&client, spec(&["output-hold", "60000"]), LONG);
    let marker = tempfile::tempdir().unwrap();
    let (second, second_output) = start(&client, spec_in(marker.path(), &["output-marker"]), LONG);
    // The delivered streams prove the first began; one active request at a
    // time (D-8) keeps the second queued until the first is terminal.
    assert!(streams(first_output).await.is_some(), "the first launched");
    assert_eq!(second.cancel(), Cancellation::PreventedLaunch);
    assert_eq!(first.cancel(), Cancellation::RequestedForStartedWork);
    assert_eq!(
        process(&*outcome(first).await),
        (stopped(StopReason::Requested), true)
    );
    assert!(matches!(
        outcome(second).await.completion,
        ReportCompletion::CancelledBeforeStart
    ));
    assert!(
        streams(second_output).await.is_none(),
        "a cancel before launch delivers no streams"
    );
    assert!(
        !marker.path().join("must-not-launch").exists(),
        "the cancelled operation must not have started a process"
    );
    // Positive control: the same operation, launched, does write the marker.
    let (control, control_output) =
        start(&client, spec_in(marker.path(), &["output-marker"]), LONG);
    assert!(streams(control_output).await.is_some());
    assert_eq!(
        process(&*outcome(control).await),
        (ProcessTerminal::Exited { code: Some(0) }, false)
    );
    assert!(marker.path().join("must-not-launch").is_file());
    stop_host(host).await;
}

#[tokio::test]
async fn cancel_reaps_tree_once_and_publishes_one_outcome() {
    let (host, client) = EngineHost::start().unwrap();
    let (ticket, output) = start(
        &client,
        spec(&["output-descendant", "30000", "30000", "shared", "text"]),
        LONG,
    );
    let id = ticket.id();
    let (mut out, mut err) = streams(output).await.expect("launched");
    let descendant = Descendant::started(&mut out, &mut err).await;
    let cancelled_at = Instant::now();
    assert_eq!(
        client.cancel(id).unwrap(),
        Cancellation::RequestedForStartedWork
    );
    let first = outcome(ticket).await;
    let elapsed = cancelled_at.elapsed();
    assert!(
        elapsed < CANCEL_TO_TERMINAL,
        "cancel-to-terminal took {elapsed:?}"
    );
    assert_eq!(process(&first), (stopped(StopReason::Requested), true));
    descendant.assert_reaped();
    assert_streams_closed([&mut out, &mut err]);
    let ReportCompletion::Process {
        facts: Some(facts), ..
    } = &first.completion
    else {
        panic!("a launched process carries its facts");
    };
    assert_eq!(facts.stop_reason, Some(StopReason::Requested));
    assert!(facts.root_wait_observed && facts.root_reaped);
    assert_eq!(facts.descendant_cleanup_verified, cfg!(windows));
    for _ in 0..2 {
        let observed = outcome(client.observe(id).unwrap()).await;
        assert!(Arc::ptr_eq(&first, &observed), "one published outcome");
    }
    assert_eq!(client.cancel(id).unwrap(), Cancellation::AlreadyTerminal);
    assert!(Arc::ptr_eq(&first, &client.outcome(id).unwrap().unwrap()));
    stop_host(host).await;
}

#[tokio::test]
async fn late_cancel_after_exit_keeps_exited() {
    let (host, client) = EngineHost::start().unwrap();
    let (ticket, output) = start(&client, spec(&["exit", "7"]), LONG);
    let id = ticket.id();
    assert!(streams(output).await.is_some());
    let exited = outcome(ticket).await;
    assert_eq!(
        process(&exited),
        (ProcessTerminal::Exited { code: Some(7) }, false)
    );
    assert_eq!(client.cancel(id).unwrap(), Cancellation::AlreadyTerminal);
    let retained = client.outcome(id).unwrap().unwrap();
    assert!(Arc::ptr_eq(&exited, &retained));
    assert_eq!(
        process(&retained),
        (ProcessTerminal::Exited { code: Some(7) }, false)
    );
    stop_host(host).await;
}

#[tokio::test]
async fn timeout_publishes_one_stopped_timeout() {
    let (host, client) = EngineHost::start().unwrap();
    let (ticket, output) = start(
        &client,
        spec(&["output-hold", "60000"]),
        Duration::from_millis(200),
    );
    let id = ticket.id();
    assert!(streams(output).await.is_some());
    let timed_out = outcome(ticket).await;
    assert_eq!(process(&timed_out), (stopped(StopReason::Timeout), false));
    assert_eq!(client.cancel(id).unwrap(), Cancellation::AlreadyTerminal);
    assert!(Arc::ptr_eq(
        &timed_out,
        &client.outcome(id).unwrap().unwrap()
    ));
    stop_host(host).await;
}

#[tokio::test]
async fn cancel_shutdown_reaps_before_ack() {
    let (host, client) = EngineHost::start().unwrap();
    let (ticket, output) = start(
        &client,
        spec(&["output-descendant", "30000", "30000", "shared", "text"]),
        LONG,
    );
    let id = ticket.id();
    let (mut out, mut err) = streams(output).await.expect("launched");
    let descendant = Descendant::started(&mut out, &mut err).await;
    let stopping = host.request_shutdown(ShutdownChoice::Cancel);
    // Nothing holds a Cancel shutdown open, so the host may already have
    // stopped by the time this admission runs (seen on a Linux CI runner).
    // Either answer refuses admission; the Wait test below holds its host
    // open and requires ShuttingDown exactly.
    let refused = client.start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text);
    assert!(
        matches!(
            refused,
            Err(EngineError::ShuttingDown | EngineError::Stopped)
        ),
        "admission after a Cancel shutdown request: {:?}",
        refused.map(|(ticket, _)| ticket.id())
    );
    tokio::time::timeout(BOUND, stopping.wait())
        .await
        .expect("bounded Cancel shutdown")
        .unwrap();
    // Read at once: the acknowledgment follows the published process outcome.
    let retained = client
        .outcome(id)
        .unwrap()
        .expect("published before the runtime stopped");
    assert_eq!(process(&retained), (stopped(StopReason::Requested), true));
    descendant.assert_reaped();
    assert_streams_closed([&mut out, &mut err]);
    host.join().unwrap();
    assert!(Arc::ptr_eq(&retained, &outcome(ticket).await));
}

#[tokio::test]
async fn wait_shutdown_lets_operation_finish() {
    let (host, client) = EngineHost::start().unwrap();
    let gate = tempfile::tempdir().unwrap();
    let (ticket, output) = start(
        &client,
        spec_in(gate.path(), &["output-release", "30000"]),
        LONG,
    );
    let id = ticket.id();
    let (mut out, _err) = streams(output).await.expect("launched");
    assert_eq!(next_text(&mut out).await, "waiting");
    let stopping = host.request_shutdown(ShutdownChoice::Wait);
    assert!(matches!(
        client.start_process(spec(&["exit", "0"]), LONG, OutputProtocol::Text),
        Err(EngineError::ShuttingDown)
    ));
    // The helper cannot exit before the release file exists, so a Wait
    // shutdown must still be pending and the operation still running.
    assert!(host
        .request_shutdown(ShutdownChoice::Wait)
        .wait()
        .now_or_never()
        .is_none());
    assert_eq!(client.phase(id), Ok(RequestPhase::Running));
    std::fs::write(gate.path().join("release"), b"").unwrap();
    tokio::time::timeout(BOUND, stopping.wait())
        .await
        .expect("bounded Wait shutdown")
        .unwrap();
    let retained = client
        .outcome(id)
        .unwrap()
        .expect("published before the runtime stopped");
    assert_eq!(
        process(&retained),
        (ProcessTerminal::Exited { code: Some(0) }, false)
    );
    host.join().unwrap();
    assert!(Arc::ptr_eq(&retained, &outcome(ticket).await));
}

#[tokio::test]
async fn phase_reports_queued_running_cancelling_terminal() {
    let (host, client) = EngineHost::start().unwrap();
    let (running, running_output) = start(&client, spec(&["output-hold", "60000"]), LONG);
    let (queued, queued_output) = start(&client, spec(&["exit", "0"]), LONG);
    let (running_id, queued_id) = (running.id(), queued.id());
    // One active request at a time: the second cannot begin before the
    // first is terminal, whether or not the first has begun yet.
    assert_eq!(client.phase(queued_id), Ok(RequestPhase::Queued));
    assert!(streams(running_output).await.is_some());
    assert_eq!(client.phase(running_id), Ok(RequestPhase::Running));
    assert_eq!(queued.cancel(), Cancellation::PreventedLaunch);
    // The host only dequeues after the first is terminal, so the cancelled
    // request stays cancelling, not terminal, until then.
    assert_eq!(client.phase(queued_id), Ok(RequestPhase::Cancelling));
    assert_eq!(running.cancel(), Cancellation::RequestedForStartedWork);
    // The cancel moved it out of Running for good; whether the reap has
    // already been published by now is a race this test does not decide.
    assert!(matches!(
        client.phase(running_id),
        Ok(RequestPhase::Cancelling | RequestPhase::Terminal)
    ));
    outcome(running).await;
    assert_eq!(client.phase(running_id), Ok(RequestPhase::Terminal));
    assert!(matches!(
        outcome(queued).await.completion,
        ReportCompletion::CancelledBeforeStart
    ));
    assert_eq!(client.phase(queued_id), Ok(RequestPhase::Terminal));
    assert!(streams(queued_output).await.is_none());
    client.release(running_id).unwrap();
    assert_eq!(
        client.phase(running_id),
        Err(EngineError::UnknownRequest(running_id))
    );
    stop_host(host).await;
}

/// D-3: a launch failure is that request's outcome, never the host's: the
/// host serves the next operation. The file passes resolution, then cannot
/// start. Windows refuses a text file named `.exe` as a bad image. On Unix
/// the file loses its exec bit after resolution, so launch refuses it: a text
/// file with the exec bit is not enough there, because macOS `posix_spawnp`
/// hands an ENOEXEC file to `/bin/sh` and it starts (CI, 2026-12-20).
#[tokio::test]
async fn launch_failure_is_one_outcome_and_the_host_keeps_serving() {
    let dir = tempfile::tempdir().unwrap();
    let name = if cfg!(windows) {
        "not-a-program.exe"
    } else {
        "not-a-program"
    };
    let bogus = dir.path().join(name);
    std::fs::write(&bogus, b"plain text, not an executable image\n").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bogus, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let unlaunchable = ProgramSpec::resolve(&bogus, vec![], dir.path(), vec![]).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&bogus, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    let (host, client) = EngineHost::start().unwrap();
    let (ticket, output) = start(&client, unlaunchable, LONG);
    let failed = outcome(ticket).await;
    assert!(matches!(
        failed.completion,
        ReportCompletion::Process {
            terminal: ProcessTerminal::LaunchFailed,
            facts: None,
            cancellation_requested: false,
        }
    ));
    assert!(streams(output).await.is_none(), "nothing was launched");
    let (next, next_output) = start(&client, spec(&["exit", "0"]), LONG);
    assert!(streams(next_output).await.is_some());
    assert_eq!(
        process(&*outcome(next).await),
        (ProcessTerminal::Exited { code: Some(0) }, false)
    );
    stop_host(host).await;
}
