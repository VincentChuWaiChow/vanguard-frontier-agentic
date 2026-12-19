//! Actual pipe pressure contracts, not descendant/native cleanup acceptance.
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use vfa_engine::engine::export_protocol::{ExpectedFile, FinalArtifact, ProtocolError};
use vfa_engine::subprocess::bounded::{
    BoundedOutputHandle, OutputCompletion, OutputProtocol, StopReason, RAW_BUDGET,
};
use vfa_engine::subprocess::program::ProgramSpec;
use vfa_engine::subprocess::SubprocessExecutor;

#[path = "support/fixture_dir.rs"]
mod fixture_dir;

/// The compiled helper is published once per helper source under the Cargo
/// target directory; only its path is static, so nothing is leaked per run.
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
fn spec(args: &[&str]) -> ProgramSpec {
    // The shared fixture directory is the cwd: no mode used here writes to it.
    let cwd = helper().parent().unwrap();
    ProgramSpec::resolve(helper(), args.iter().map(Into::into).collect(), cwd, vec![]).unwrap()
}
/// Never `completed()`: a supervisor that cannot finish must fail the test
/// instead of hanging it.
async fn bounded_completion(handle: &mut BoundedOutputHandle) -> Arc<OutputCompletion> {
    tokio::time::timeout(Duration::from_secs(15), handle.wait())
        .await
        .expect("wait() must be bounded by the timeout and the stop grace")
        .unwrap()
}
async fn launch(args: &[&str], protocol: OutputProtocol) -> BoundedOutputHandle {
    SubprocessExecutor::spawn_bounded(&spec(args), Duration::from_secs(30), protocol)
        .await
        .unwrap()
}
async fn completed(handle: &mut BoundedOutputHandle) -> Arc<OutputCompletion> {
    match tokio::time::timeout(Duration::from_secs(40), handle.wait()).await {
        Ok(result) => result.unwrap(),
        Err(_) => {
            handle.request_root_stop();
            let _ = handle.wait().await;
            panic!("bounded completion deadline");
        }
    }
}
fn plan() -> OutputProtocol {
    OutputProtocol::Export {
        digest: "a".repeat(64),
        files: vec![ExpectedFile {
            path: "result.txt".into(),
            final_artifact: FinalArtifact {
                sha256: "b".repeat(64),
                size: 7,
                mode: 420,
            },
        }],
    }
}
#[tokio::test]
async fn dual_64m_unterminated_pipes_drain_without_consumers() {
    let mut h = launch(&["output-dual", "67108864", "plain"], OutputProtocol::Text).await;
    let c = completed(&mut h).await;
    assert_eq!(c.exit_code, Some(0));
    assert_eq!(c.stop_reason, None);
    for s in [&c.stdout, &c.stderr] {
        assert_eq!(s.bytes_read, 67108864);
        assert!(s.eof);
        assert_eq!(s.truncated_records, 1);
        assert_eq!(s.truncated_bytes, 67108864 - 4096);
    }
    #[cfg(unix)]
    assert!(!c.descendant_cleanup_verified);
    // Windows observes the job empty on every completion.
    #[cfg(windows)]
    assert!(c.descendant_cleanup_verified && c.io_error.is_none());
    let b = h.budget();
    assert_eq!(b.limit, 8388608);
    assert_eq!(RAW_BUDGET, b.limit);
    assert!(b.peak <= b.limit);
    assert!(Arc::ptr_eq(&c, &completed(&mut h).await));
}
#[tokio::test]
async fn closed_long_records_count_only_whole_record_loss() {
    let mut h = launch(&["output-dual", "67108864", "plain"], OutputProtocol::Text).await;
    // The current-thread runtime cannot poll the supervisor until our next
    // await, so both display receivers are deterministically closed first.
    drop(h.take_stdout());
    drop(h.take_stderr());
    let c = completed(&mut h).await;
    assert_eq!(c.exit_code, Some(0));
    assert_eq!(c.stop_reason, None);
    assert!(c.root_wait_observed && c.root_reaped);
    for stream in [&c.stdout, &c.stderr] {
        assert_eq!(stream.bytes_read, 67108864);
        assert!(stream.eof);
        assert_eq!(stream.dropped_bytes, stream.bytes_read);
        assert_eq!(stream.dropped_records, 1);
        assert_eq!(stream.truncated_bytes, 0);
        assert_eq!(stream.truncated_records, 0);
    }
}
#[tokio::test]
async fn held_records_and_closed_consumers_do_not_block_and_keep_permits() {
    let mut h = launch(&["output-dual", "16777216", "lines"], OutputProtocol::Text).await;
    let mut out = h.take_stdout().unwrap();
    let mut err = h.take_stderr().unwrap();
    let first = out.recv().await.unwrap();
    assert_eq!(first.text().len(), 4095);
    drop(err.recv().await.unwrap());
    drop(err);
    let c = completed(&mut h).await;
    assert_eq!(c.stdout.bytes_read, 16777216);
    assert_eq!(c.stderr.bytes_read, 16777216);
    assert!(c.stdout.dropped_records > 0);
    assert!(c.stderr.dropped_records > 0);
    assert_eq!(c.stdout.dropped_bytes, c.stdout.dropped_records * 4096);
    assert_eq!(c.stderr.dropped_bytes, c.stderr.dropped_records * 4096);
    let b = h.budget();
    assert!(b.stdout_payload > 0);
    assert!(b.stdout_payload <= b.per_stream_payload_limit);
    assert!(b.peak <= RAW_BUDGET);
    assert!(b.stderr_peak_payload > 0);
    drop(out);
    let held = h.budget();
    assert_eq!(held.stdout_payload, 4096);
    drop(first);
    assert_eq!(h.budget().stdout_payload, 0);
}
#[tokio::test]
async fn both_streams_have_reserved_capacity_and_one_cumulative_cap() {
    let mut h = launch(&["output-dual", "16777216", "lines"], OutputProtocol::Text).await;
    let c = completed(&mut h).await;
    assert!(c.stdout.dropped_records > 0 && c.stderr.dropped_records > 0);
    let b = h.budget();
    assert!(b.stdout_payload > 0 && b.stderr_payload > 0);
    assert!(
        b.stdout_payload <= b.per_stream_payload_limit
            && b.stderr_payload <= b.per_stream_payload_limit
    );
    assert!(b.stdout_payload + b.stderr_payload + b.fixed_reservation <= RAW_BUDGET);
    assert!(b.peak <= RAW_BUDGET);
}
#[tokio::test]
async fn unicode_invalid_and_split_sequences_are_bounded_valid_text() {
    let mut h = launch(&["output-unicode"], OutputProtocol::Text).await;
    let mut out = h.take_stdout().unwrap();
    let c = completed(&mut h).await;
    assert_eq!(c.exit_code, Some(0));
    let a = out.recv().await.unwrap();
    assert_eq!(a.text(), "hello Ω 🦀");
    assert!(!a.truncated);
    let b = out.recv().await.unwrap();
    assert_eq!(b.text(), "x�y");
    let c = out.recv().await.unwrap();
    assert!(c.text().len() <= 4096);
    assert!(c.truncated);
    assert!(c.text().ends_with('a'));
}
#[tokio::test]
async fn empty_records_are_slot_bounded() {
    let mut h = launch(&["output-empty", "20000"], OutputProtocol::Text).await;
    let c = completed(&mut h).await;
    assert_eq!(c.stdout.bytes_read, 20000);
    assert!(c.stdout.dropped_records > 0);
    assert_eq!(c.stdout.dropped_records, c.stdout.dropped_bytes);
    assert!(h.budget().stdout_payload <= h.budget().per_stream_payload_limit);
}
#[tokio::test]
async fn cancelled_wait_observer_and_explicit_stop_reap_root() {
    let mut h = launch(&["output-pause", "1000"], OutputProtocol::Text).await;
    assert!(tokio::time::timeout(Duration::from_millis(10), h.wait())
        .await
        .is_err());
    h.request_root_stop();
    let c = completed(&mut h).await;
    assert_eq!(c.stop_reason, Some(StopReason::Requested));
    assert!(c.root_wait_observed);
    assert!(c.stdout.eof && c.stderr.eof);
    #[cfg(unix)]
    assert!(!c.descendant_cleanup_verified);
    // The stop terminates the job, which is then observed empty.
    #[cfg(windows)]
    assert!(c.descendant_cleanup_verified && c.io_error.is_none());
    assert!(Arc::ptr_eq(&c, &completed(&mut h).await));
}
#[tokio::test]
async fn timeout_and_nonzero_are_reliably_observed() {
    let mut h = SubprocessExecutor::spawn_bounded(
        &spec(&["output-pause", "1000"]),
        Duration::from_millis(10),
        OutputProtocol::Text,
    )
    .await
    .unwrap();
    assert_eq!(
        completed(&mut h).await.stop_reason,
        Some(StopReason::Timeout)
    );
    let mut h = launch(&["exit", "7"], OutputProtocol::Text).await;
    let c = completed(&mut h).await;
    assert_eq!(c.exit_code, Some(7));
    assert_eq!(c.stop_reason, None);
}
#[tokio::test]
async fn export_uses_raw_stdout_before_loss_and_retains_effects_on_error() {
    for mode in ["valid", "overflow", "invalid", "hostile", "wire-overflow"] {
        let mut protocol = plan();
        if mode == "wire-overflow" {
            if let OutputProtocol::Export { files, .. } = &mut protocol {
                for index in 1..200 {
                    files.push(ExpectedFile {
                        path: format!("f{index}"),
                        final_artifact: files[0].final_artifact.clone(),
                    });
                }
            }
        }
        let mut h = launch(&["output-export", mode], protocol).await;
        drop(h.take_stdout());
        drop(h.take_stderr());
        let c = completed(&mut h).await;
        let parser = c.export().unwrap();
        if mode == "wire-overflow" {
            assert_eq!(parser.outcomes().len(), 127);
        } else {
            assert_eq!(parser.outcomes().len(), 1, "{mode}");
        }
        assert!(c.stderr.bytes_read > 0);
        if mode == "valid" {
            assert_eq!(c.protocol_error, None);
            assert!(parser.summary().is_some());
        } else {
            let expected = match mode {
                "overflow" => ProtocolError::RecordLimit,
                "wire-overflow" => ProtocolError::ProtocolLimit,
                _ => ProtocolError::InvalidRecord,
            };
            assert_eq!(c.protocol_error, Some(expected));
            assert_eq!(c.stop_reason, Some(StopReason::Protocol));
        }
        assert_eq!(h.budget().stdout_payload, 0);
        assert!(c.root_wait_observed && c.root_reaped);
        assert_eq!(h.budget().fixed_reservation, 2 * 3 * 4096 + 32 * 65536);
        assert!(h.budget().peak <= RAW_BUDGET);
    }
}
#[tokio::test]
async fn invalid_export_plan_rejects_before_child_launch() {
    // Timing-independent oracle: the program is resolved and then removed, so
    // any path that reaches launch (or its launch-time recheck) fails with a
    // non-protocol error. Only plan validation that runs first is InvalidPlan.
    let dir = tempfile::tempdir().unwrap();
    let exe = dir
        .path()
        .join(format!("removed-helper{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(helper(), &exe).unwrap();
    let removed =
        ProgramSpec::resolve(&exe, vec!["output-marker".into()], dir.path(), vec![]).unwrap();
    std::fs::remove_file(&exe).unwrap();
    // Positive control: this spec can no longer launch, and says so differently.
    let launch =
        SubprocessExecutor::spawn_bounded(&removed, Duration::from_secs(3), OutputProtocol::Text)
            .await;
    let launch_error = launch.err().expect("a removed program must not launch");
    assert_eq!(launch_error.downcast_ref::<ProtocolError>(), None);
    let rejected = SubprocessExecutor::spawn_bounded(
        &removed,
        Duration::from_secs(3),
        OutputProtocol::Export {
            digest: "invalid".into(),
            files: vec![],
        },
    )
    .await;
    let error = rejected.err().expect("an invalid plan must be rejected");
    assert_eq!(
        error.downcast_ref::<ProtocolError>(),
        Some(&ProtocolError::InvalidPlan)
    );
    assert!(!dir.path().join("must-not-launch").exists());
}
#[tokio::test]
async fn timeout_stops_a_pipe_holding_descendant_after_the_root_exits() {
    // The root exits at once; its descendant, in the root's process group,
    // keeps both pipes open for up to 30 s.
    let started = Instant::now();
    let mut h = SubprocessExecutor::spawn_bounded(
        &spec(&["output-descendant", "30000", "0", "shared", "text"]),
        Duration::from_secs(1),
        OutputProtocol::Text,
    )
    .await
    .unwrap();
    drop(h.take_stdout());
    drop(h.take_stderr());
    let c = bounded_completion(&mut h).await;
    assert_eq!(c.stop_reason, Some(StopReason::Timeout));
    assert!(c.root_wait_observed && c.root_reaped);
    assert_eq!(c.exit_code, Some(0));
    assert!(started.elapsed() < Duration::from_secs(15));
    // Pipe EOF before the stop grace proves the group signal reached the
    // descendant. Windows has no process group here; only the grace bounds it.
    #[cfg(unix)]
    assert!(c.stdout.eof && c.stderr.eof);
    #[cfg(unix)]
    assert!(!c.descendant_cleanup_verified);
    // The timeout's job stop reaches the descendant and the job is then
    // observed empty.
    #[cfg(windows)]
    assert!(c.descendant_cleanup_verified && c.io_error.is_none());
}
#[tokio::test]
async fn requested_stop_reaches_a_live_root_and_its_descendant() {
    let mut h = SubprocessExecutor::spawn_bounded(
        &spec(&["output-descendant", "30000", "30000", "shared", "text"]),
        Duration::from_secs(60),
        OutputProtocol::Text,
    )
    .await
    .unwrap();
    let mut out = h.take_stdout().unwrap();
    drop(h.take_stderr());
    // The descendant exists before the stop is requested; no sleep-as-proof.
    let started = tokio::time::timeout(Duration::from_secs(15), out.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(started.text(), "descendant-started");
    drop(started);
    drop(out);
    h.request_root_stop();
    let c = bounded_completion(&mut h).await;
    assert_eq!(c.stop_reason, Some(StopReason::Requested));
    assert!(c.root_wait_observed && c.root_reaped);
    assert_ne!(c.exit_code, Some(0));
    #[cfg(unix)]
    assert!(c.stdout.eof && c.stderr.eof);
}
#[tokio::test]
async fn stop_grace_bounds_wait_when_a_descendant_escapes_the_group() {
    // The descendant leaves the root's process group (Unix), so no signal sent
    // by the supervisor reaches it; wait() must still end after the grace.
    let mut h = SubprocessExecutor::spawn_bounded(
        &spec(&["output-descendant", "30000", "0", "own", "text"]),
        Duration::from_secs(1),
        OutputProtocol::Text,
    )
    .await
    .unwrap();
    drop(h.take_stdout());
    #[cfg(unix)]
    drop(h.take_stderr());
    #[cfg(windows)]
    let descendant = windows_job::descendant(&mut h).await;
    let c = bounded_completion(&mut h).await;
    assert_eq!(c.stop_reason, Some(StopReason::Timeout));
    assert!(c.root_reaped);
    // The abandoned pipes never reported EOF, and the stats say so.
    #[cfg(unix)]
    assert!(!c.stdout.eof && !c.stderr.eof);
    // Windows has no process group to escape: `own` is a no-op there, the
    // descendant stays in the root's Job Object, and the timeout's job stop
    // kills it, so both pipes reach EOF and the job is observed empty.
    #[cfg(windows)]
    windows_job::assert_job_stop_reached(&c, &descendant);
}
/// Kernel state of `pid` (`'Z'` for an unreaped zombie), or None once the pid
/// is gone.
#[cfg(unix)]
fn process_state(pid: u32) -> Option<char> {
    #[cfg(target_os = "linux")]
    {
        let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        // The state follows the parenthesised command name, which may hold ") ".
        stat.rsplit_once(") ")?.1.chars().next()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let output = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", &pid.to_string()])
            .output()
            .expect("ps is required to observe the root's state");
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .chars()
            .next()
    }
}
#[cfg(unix)]
#[tokio::test]
async fn an_exited_root_stays_unreaped_while_an_escaped_descendant_holds_the_pipes() {
    // The root exits at once; its descendant left the root's process group and
    // holds both pipes. The stop signals group -root_pid, so the root must not
    // be reaped before it: a reaped root frees that id for an unrelated group.
    let mut h = SubprocessExecutor::spawn_bounded(
        &spec(&["output-descendant", "30000", "0", "own", "text"]),
        Duration::from_secs(3),
        OutputProtocol::Text,
    )
    .await
    .unwrap();
    let mut out = h.take_stdout().unwrap();
    drop(h.take_stderr());
    let mut next = async || {
        tokio::time::timeout(Duration::from_secs(15), out.recv())
            .await
            .expect("the helper reports its root")
            .expect("stdout record")
            .text()
            .to_owned()
    };
    assert_eq!(next().await, "descendant-started");
    let root: u32 = next()
        .await
        .strip_prefix("root ")
        .expect("root record")
        .parse()
        .unwrap();
    drop(out);
    // The root exits right after that record. Bounded poll until it has.
    let exited_by = Instant::now() + Duration::from_secs(2);
    let mut state = process_state(root);
    while state.is_some_and(|state| state != 'Z') && Instant::now() < exited_by {
        tokio::time::sleep(Duration::from_millis(20)).await;
        state = process_state(root);
    }
    assert_eq!(
        state,
        Some('Z'),
        "the exited root was reaped before the stop"
    );
    // Still pinned well after it exited, and before the 3 s timeout fires.
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(process_state(root), Some('Z'), "reaped before the stop");
    let c = bounded_completion(&mut h).await;
    assert_eq!(c.stop_reason, Some(StopReason::Timeout));
    assert!(c.root_wait_observed && c.root_reaped);
    assert_eq!(c.exit_code, Some(0));
    assert_eq!(c.io_error, None);
    assert!(!c.stdout.eof && !c.stderr.eof);
}
#[tokio::test]
async fn export_is_incomplete_when_stdout_ends_without_eof() {
    // A complete, SUCCEEDED protocol and exit 0, but stdout never reaches EOF:
    // an escaped descendant holds it until the stop grace abandons the drain.
    let mut h = SubprocessExecutor::spawn_bounded(
        &spec(&["output-descendant", "30000", "0", "own", "export"]),
        Duration::from_secs(1),
        plan(),
    )
    .await
    .unwrap();
    drop(h.take_stdout());
    #[cfg(unix)]
    drop(h.take_stderr());
    #[cfg(windows)]
    let descendant = windows_job::descendant(&mut h).await;
    let c = bounded_completion(&mut h).await;
    assert_eq!(c.exit_code, Some(0));
    #[cfg(unix)]
    assert!(!c.stdout.eof);
    assert!(c.export().unwrap().summary().is_some());
    #[cfg(unix)]
    assert_eq!(c.protocol_error, Some(ProtocolError::Incomplete));
    assert_eq!(c.stop_reason, Some(StopReason::Timeout));
    // On Windows the descendant cannot escape the root's Job Object, so the
    // timeout's job stop kills it and stdout reaches EOF. The completion still
    // reports the timeout, never a plain completion; whether a timed-out run
    // with a complete protocol is acceptable is task 2.4's decision, so the
    // protocol verdict is deliberately not pinned here.
    #[cfg(windows)]
    windows_job::assert_job_stop_reached(&c, &descendant);
}
#[tokio::test]
async fn redacted_truncation_describes_the_projection_the_record_carries() {
    for case in ["eof-marker", "escapes"] {
        let mut h = SubprocessExecutor::spawn_bounded_redacted(
            &spec(&["output-redaction", case]),
            Duration::from_secs(30),
            OutputProtocol::Text,
        )
        .await
        .unwrap();
        let mut out = h.take_stdout().unwrap();
        let c = completed(&mut h).await;
        let record = out.recv().await.unwrap();
        assert!(out.recv().await.is_none(), "{case}");
        let flagged = u64::from(record.truncated);
        // The per-record flag and the completion stats count the same records.
        assert_eq!(c.stdout.truncated_records, flagged, "{case}");
        assert_eq!(c.stdout.truncated_bytes > 0, record.truncated, "{case}");
        match case {
            // Raw line 4086 bytes fits; the 4080-space projection plus the EOF
            // incomplete-output marker does not.
            "eof-marker" => {
                assert_eq!(c.stdout.bytes_read, 4086);
                assert!(record.truncated);
                assert_eq!(record.text().len(), 4096);
                assert!(!record.text().contains(concat!("sk", "-")));
            }
            // Raw line 6006 bytes exceeds the raw prefix; the projection fits.
            _ => {
                assert_eq!(c.stdout.bytes_read, 6006);
                assert_eq!(record.text(), "hello");
                assert!(!record.truncated);
            }
        }
    }
}
/// Windows observation of the bounded path's Job Object stop: the
/// `output-descendant` helper reports its descendant's pid on stderr there.
#[cfg(windows)]
mod windows_job {
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use std::time::Duration;
    use vfa_engine::subprocess::bounded::{BoundedOutputHandle, OutputCompletion};
    use vfa_engine::subprocess::windows::JOB_EMPTY_BOUND;
    use windows_sys::Win32::Foundation::{FALSE, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    };

    /// Reads the `descendant <pid>` record (heartbeat dots can only precede
    /// it) and opens the descendant while it still holds, so the PID names
    /// it; the handle then outlives the process, so no PID reuse aliases it.
    pub async fn descendant(handle: &mut BoundedOutputHandle) -> OwnedHandle {
        let mut stderr = handle.take_stderr().unwrap();
        let pid = tokio::time::timeout(Duration::from_secs(10), async {
            loop {
                let record = stderr
                    .recv()
                    .await
                    .expect("the helper reports its descendant on stderr");
                if let Some((_, pid)) = record.text().rsplit_once("descendant ") {
                    break pid.trim().parse::<u32>().expect("numeric descendant pid");
                }
            }
        })
        .await
        .expect("the descendant record must actually arrive; no sleep-as-proof");
        // SAFETY: OpenProcess takes only plain values and dereferences no
        // pointer. The result is checked for NULL before ownership is taken,
        // and the OwnedHandle is its sole owner, so it is closed exactly once.
        unsafe {
            let raw = OpenProcess(
                PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION,
                FALSE,
                pid,
            );
            assert!(
                !raw.is_null(),
                "OpenProcess({pid}) failed: {}",
                std::io::Error::last_os_error()
            );
            OwnedHandle::from_raw_handle(raw)
        }
    }

    /// The Windows contract after a bounded stop or timeout: the job stop
    /// reached the pipe-holding descendant, so both pipes reached EOF, the job
    /// was observed empty (no JobStop/JobDrain failure), and the descendant is
    /// observed gone within JOB_EMPTY_BOUND.
    pub fn assert_job_stop_reached(c: &OutputCompletion, descendant: &OwnedHandle) {
        assert!(
            c.stdout.eof && c.stderr.eof,
            "the job stop must reach the descendant, so both pipes reach EOF"
        );
        assert_eq!(
            c.io_error, None,
            "the job must be stopped and observed empty"
        );
        assert!(c.descendant_cleanup_verified);
        let millis = u32::try_from(JOB_EMPTY_BOUND.as_millis()).unwrap();
        // SAFETY: `descendant` is a live owned handle opened with SYNCHRONIZE
        // and borrowed for the whole call, so it cannot close during the wait.
        let waited = unsafe { WaitForSingleObject(descendant.as_raw_handle(), millis) };
        assert_eq!(
            waited, WAIT_OBJECT_0,
            "the descendant must be observed gone within JOB_EMPTY_BOUND"
        );
    }
}
