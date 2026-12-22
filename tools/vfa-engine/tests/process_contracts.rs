//! Executable preparation contracts; not D7/native descendant or stream acceptance.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use vfa_engine::subprocess::{SubprocessExecutor, SubprocessHandle};

#[cfg(windows)]
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle};
#[cfg(windows)]
use vfa_engine::subprocess::bounded::{
    BoundedOutputHandle, OutputCompletion, OutputProtocol, OutputRecord, StopReason,
    STOP_DRAIN_GRACE,
};
#[cfg(windows)]
use vfa_engine::subprocess::program::ProgramSpec;
#[cfg(windows)]
use vfa_engine::subprocess::windows::{
    spawn_contained, WindowsJob, WindowsJobError, JOB_EMPTY_BOUND, JOB_TERMINATE_EXIT_CODE,
};
#[cfg(windows)]
use windows_sys::Win32::Foundation::{
    DuplicateHandle, DUPLICATE_SAME_ACCESS, FALSE, WAIT_OBJECT_0,
};
#[cfg(windows)]
use windows_sys::Win32::System::JobObjects::IsProcessInJob;
#[cfg(windows)]
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcess, TerminateProcess, WaitForSingleObject,
    PROCESS_DUP_HANDLE, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};

#[path = "support/process_cases.rs"]
mod process_cases;

use process_cases::Helper;

fn helper() -> Helper {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let artifacts = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| manifest.join("target"))
        .join("process-contract-fixtures");
    let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| OsString::from("rustc"));
    Helper::compile(manifest, &artifacts, &compiler)
}

async fn lines(
    handle: &mut SubprocessHandle,
    stdout_count: usize,
    stderr_count: usize,
) -> (Vec<String>, Vec<String>) {
    tokio::time::timeout(Duration::from_secs(10), async {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        loop {
            while let Some(line) = handle.try_recv_stdout() {
                stdout.push(line.content);
            }
            while let Some(line) = handle.try_recv_stderr() {
                stderr.push(line.content);
            }
            if stdout.len() >= stdout_count && stderr.len() >= stderr_count {
                return (stdout, stderr);
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("finite helper output must actually arrive; no sleep-as-proof")
}

#[tokio::test]
async fn typed_launch_preserves_literal_native_argv_cwd_and_explicit_environment() {
    let helper = helper();
    let marker = helper.cwd.join("injected-marker");
    let values = [
        "space argument",
        "Ω 空",
        "; touch injected-marker",
        "$(touch injected-marker)",
        "& echo injected>injected-marker",
        "C:\\native\\path with spaces",
        "a\"quoted\\value",
    ];
    let arguments = std::iter::once(OsString::from("snapshot"))
        .chain(values.iter().map(OsString::from))
        .collect();
    let spec = helper.spec(
        arguments,
        vec![("VFA_VISIBLE".into(), "selected-value".into())],
    );
    assert_eq!(spec.executable(), helper.executable.canonicalize().unwrap());
    assert_eq!(spec.working_directory(), helper.cwd.canonicalize().unwrap());
    assert!(
        std::env::var_os("PATH").is_some(),
        "fixture must have a genuine ambient PATH to reject"
    );
    let mut handle = SubprocessExecutor::spawn_spec(&spec, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(handle.wait().await.unwrap(), 0);
    let (stdout, stderr) = lines(&mut handle, 1, 0).await;
    assert!(stderr.is_empty());
    let actual: Value = serde_json::from_str(&stdout[0]).unwrap();
    assert_eq!(actual["arguments"], json!(values));
    let reported_cwd = PathBuf::from(actual["cwd"].as_str().unwrap());
    assert_eq!(
        reported_cwd.canonicalize().unwrap(),
        spec.working_directory()
    );
    assert_eq!(actual["environment"]["VFA_VISIBLE"], "selected-value");
    assert!(actual["environment"]["PATH"].is_null());
    assert!(actual["environment"]["AWS_SECRET_ACCESS_KEY"].is_null());
    assert!(!marker.exists(), "argv must not be evaluated as shell text");
    let json = spec.to_json().unwrap();
    assert_eq!(json["arguments"][1], "space argument");
    assert_eq!(json["environment"]["VFA_VISIBLE"], "selected-value");
}

#[tokio::test]
async fn typed_launch_returns_real_nonzero_exit_and_both_finite_streams() {
    let helper = helper();
    let spec = helper.spec(vec!["exit".into(), "37".into()], Vec::new());
    let mut handle = SubprocessExecutor::spawn_spec(&spec, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(handle.wait().await.unwrap(), 37);
    assert_eq!(handle.exit_code(), Some(37));
    let spec = helper.spec(vec!["streams".into()], Vec::new());
    let mut handle = SubprocessExecutor::spawn_spec(&spec, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(handle.wait().await.unwrap(), 0);
    let (stdout, stderr) = lines(&mut handle, 2, 2).await;
    assert_eq!(stdout, ["stdout-one", "stdout-two"]);
    assert_eq!(stderr, ["stderr-one", "stderr-two"]);
}

#[tokio::test]
async fn controlled_stdin_gate_proves_delay_and_child_is_reaped() {
    let helper = helper();
    let spec = helper.spec(vec!["gate-exit".into(), "23".into()], Vec::new());
    // Only this explicit fixture driver overrides typed stdin-null with a pipe.
    // No speculative stdin API is added to the old owned subprocess handle.
    let mut command = spec.command().unwrap();
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = tokio::process::Command::from(command).spawn().unwrap();
    let result: Result<(String, bool, String, i32), Box<dyn std::error::Error>> = async {
        let stdout = child.stdout.take().ok_or("missing stdout")?;
        let mut stdout = BufReader::new(stdout).lines();
        let ready = tokio::time::timeout(Duration::from_secs(10), stdout.next_line())
            .await??
            .ok_or("no READY")?;
        let pending = child.try_wait()?.is_none();
        let mut stdin = child.stdin.take().ok_or("missing stdin")?;
        stdin.write_all(b"G").await?;
        stdin.shutdown().await?;
        drop(stdin);
        let released = tokio::time::timeout(Duration::from_secs(10), stdout.next_line())
            .await??
            .ok_or("no RELEASED")?;
        let status = tokio::time::timeout(Duration::from_secs(10), child.wait()).await??;
        Ok((
            ready,
            pending,
            released,
            status.code().ok_or("no exit code")?,
        ))
    }
    .await;
    // On a failed observation, kill AND wait before asserting. A dropped future
    // or kill request alone would not prove even this direct child was reaped.
    if result.is_err() {
        let _ = child.kill().await;
        child
            .wait()
            .await
            .expect("failed helper observation must still reap its child");
    }
    let (ready, pending, released, code) = result.unwrap();
    assert_eq!(ready, "READY");
    assert!(
        pending,
        "child cannot exit before the explicit stdin release"
    );
    assert_eq!(released, "RELEASED");
    assert_eq!(code, 23);
    assert!(child.try_wait().unwrap().is_some());
}

// This driver deliberately bypasses legacy line queues: these tests establish
// the finite fixture contract, not reader ownership or bounded-output semantics.
async fn finite_helper_output(helper: &Helper, arguments: &[&str]) -> (u32, i32, Vec<u8>, Vec<u8>) {
    let spec = helper.spec(arguments.iter().map(OsString::from).collect(), Vec::new());
    let mut command = spec.command().unwrap();
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = tokio::process::Command::from(command).spawn().unwrap();
    let pid = child.id().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut stderr = child.stderr.take().unwrap();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let result = tokio::time::timeout(Duration::from_secs(10), async {
        tokio::try_join!(
            stdout.read_to_end(&mut out),
            stderr.read_to_end(&mut err),
            child.wait(),
        )
    })
    .await;
    if !matches!(&result, Ok(Ok(_))) {
        let _ = child.kill().await;
        child
            .wait()
            .await
            .expect("failed fixture must still be reaped");
    }
    let (_, _, status) = result
        .expect("finite helper must complete within the observation bound")
        .expect("finite fixture reads and wait must succeed");
    assert!(child.try_wait().unwrap().is_some());
    (
        pid,
        status.code().expect("fixture must exit normally"),
        out,
        err,
    )
}

#[tokio::test]
async fn controlled_tree_observes_every_join_before_parent_exit() {
    let helper = helper();
    for depth in [0, 2, 3] {
        for code in [0, 37] {
            let (pid, status, stdout, stderr) =
                finite_helper_output(&helper, &["tree", &depth.to_string(), &code.to_string()])
                    .await;
            assert_eq!(
                status,
                code,
                "helper stderr: {}",
                String::from_utf8_lossy(&stderr)
            );
            assert!(stderr.is_empty());
            let records: Vec<Value> = std::str::from_utf8(&stdout)
                .unwrap()
                .lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect();
            assert_eq!(records.len(), (4 * depth + 2) as usize);
            let starts: Vec<_> = records.iter().filter(|r| r["event"] == "started").collect();
            assert_eq!(starts.len(), (depth + 1) as usize);
            let pids: std::collections::HashSet<_> =
                starts.iter().map(|r| r["pid"].as_u64().unwrap()).collect();
            assert_eq!(
                pids.len(),
                starts.len(),
                "each level must be a real distinct process"
            );
            assert!(!pids.contains(&u64::from(std::process::id())));
            assert_eq!(
                records.first().unwrap(),
                &json!({"event":"started","pid":pid,"depth":depth})
            );
            assert_eq!(
                records.last().unwrap(),
                &json!({"event":"exiting","pid":pid,"depth":depth,"code":code})
            );
            for level in 0..=depth {
                let start = starts.iter().find(|r| r["depth"] == level).unwrap();
                let id = start["pid"].as_u64().unwrap();
                let own: Vec<_> = records
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r["pid"] == id)
                    .collect();
                assert_eq!(own.len(), if level == 0 { 2 } else { 4 });
                assert_eq!(own[0].1, &json!({"event":"started","pid":id,"depth":level}));
                assert_eq!(
                    own.last().unwrap().1,
                    &json!({"event":"exiting","pid":id,"depth":level,"code":code})
                );
                if level > 0 {
                    let child = starts.iter().find(|r| r["depth"] == level - 1).unwrap();
                    let child_id = child["pid"].as_u64().unwrap();
                    assert_eq!(
                        own[1].1,
                        &json!({"event":"spawned","pid":id,"depth":level,"child":child_id})
                    );
                    assert_eq!(
                        own[2].1,
                        &json!({"event":"joined","pid":id,"depth":level,"child":child_id,"code":code})
                    );
                    let child_exit = records
                        .iter()
                        .position(|r| r["event"] == "exiting" && r["pid"] == child_id)
                        .unwrap();
                    assert!(
                        child_exit < own[2].0,
                        "parent JOINED must follow child's terminal record"
                    );
                }
            }
        }
    }
}

#[tokio::test]
async fn controlled_tree_rejects_invalid_inputs_before_any_tree_starts() {
    let helper = helper();
    for arguments in [
        vec!["tree"],
        vec!["tree", "2"],
        vec!["tree", "4", "0"],
        vec!["tree", "-1", "0"],
        vec!["tree", "invalid", "0"],
        vec!["tree", "256", "0"],
        vec!["tree", "2", "256"],
        vec!["tree", "2", "-1"],
        vec!["tree", "2", "invalid"],
        vec!["tree", "2", "0", "extra"],
    ] {
        let (_, status, stdout, stderr) = finite_helper_output(&helper, &arguments).await;
        assert_eq!(status, 64);
        assert!(
            stdout.is_empty(),
            "invalid tree input must not start a process tree"
        );
        assert!(std::str::from_utf8(&stderr)
            .unwrap()
            .starts_with("controlled process helper:"));
    }
}

#[test]
fn invalid_paths_arguments_and_environment_fail_without_execution() {
    process_cases::invalid_paths_arguments_and_environment_fail_without_execution();
}

#[test]
fn debug_hides_selected_environment_values_and_arguments() {
    process_cases::debug_hides_selected_environment_values_and_arguments();
}

#[cfg(any(unix, windows))]
#[test]
fn native_non_unicode_paths_and_arguments_are_preserved_but_json_fails() {
    process_cases::native_non_unicode_paths_and_arguments_are_preserved_but_json_fails();
}

#[cfg(windows)]
#[test]
fn windows_batch_files_are_not_admitted_as_shell_free_executables() {
    process_cases::windows_batch_files_are_not_admitted_as_shell_free_executables();
}

#[cfg(windows)]
#[test]
fn windows_unpaired_surrogate_executable_launches_but_json_fails() {
    process_cases::windows_unpaired_surrogate_executable_launches_but_json_fails(&helper());
}

#[cfg(windows)]
#[test]
fn windows_drive_relative_paths_are_refused() {
    process_cases::windows_drive_relative_paths_are_refused(&helper());
}

#[cfg(windows)]
#[test]
fn windows_unc_paths_keep_their_identity_and_launch() {
    process_cases::windows_unc_paths_keep_their_identity_and_launch(&helper());
}

#[test]
fn finite_program_launch_preserves_literal_inputs_and_reaps_child() {
    process_cases::finite_launch_contracts(&helper());
}

/// Opens a waitable, query-only handle. Callers open it while the target is
/// known to be holding, so the PID still names that process; the handle then
/// stays valid after the process terminates, so no later PID reuse aliases it.
#[cfg(windows)]
fn open_waitable(pid: u32) -> OwnedHandle {
    open_process(pid, PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION)
}

/// As [`open_waitable`], with PROCESS_TERMINATE so a test can kill a process
/// it finds outside every engine job instead of leaking it.
#[cfg(windows)]
fn open_terminable(pid: u32) -> OwnedHandle {
    open_process(
        pid,
        PROCESS_SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE,
    )
}

#[cfg(windows)]
fn open_process(pid: u32, access: u32) -> OwnedHandle {
    // SAFETY: OpenProcess takes only plain values and dereferences no pointer.
    // The result is checked for NULL before ownership is taken, and the
    // OwnedHandle is its sole owner, so the handle is closed exactly once.
    unsafe {
        let raw = OpenProcess(access, FALSE, pid);
        assert!(
            !raw.is_null(),
            "OpenProcess({pid}) failed: {}",
            std::io::Error::last_os_error()
        );
        OwnedHandle::from_raw_handle(raw)
    }
}

/// Best-effort kill of a process opened by [`open_terminable`]; the caller
/// is about to fail, so a failure here is reported, not raised.
#[cfg(windows)]
fn terminate(process: &OwnedHandle) {
    // SAFETY: `process` is a live owned handle opened with PROCESS_TERMINATE
    // and borrowed for the whole call.
    if unsafe { TerminateProcess(process.as_raw_handle(), JOB_TERMINATE_EXIT_CODE) } == 0 {
        eprintln!(
            "TerminateProcess failed: {}",
            std::io::Error::last_os_error()
        );
    }
}

/// True only when the process object is observed signaled (terminated)
/// within `bound`. Never INFINITE: every wait in these tests is bounded.
#[cfg(windows)]
fn gone_within(process: &OwnedHandle, bound: Duration) -> bool {
    let millis = u32::try_from(bound.as_millis())
        .unwrap_or(u32::MAX - 1)
        .min(u32::MAX - 1);
    // SAFETY: `process` is a live owned handle opened with SYNCHRONIZE and
    // borrowed for the whole call, so it cannot be closed while the wait runs.
    unsafe { WaitForSingleObject(process.as_raw_handle(), millis) == WAIT_OBJECT_0 }
}

/// The nested-job inner role proves it really runs inside the outer job.
#[cfg(windows)]
fn current_process_in_any_job() -> bool {
    let mut in_job = 0;
    // SAFETY: GetCurrentProcess returns a pseudo-handle that needs no close; a
    // null job handle asks about any job; `in_job` is a live, writable BOOL.
    let ok = unsafe { IsProcessInJob(GetCurrentProcess(), std::ptr::null_mut(), &mut in_job) };
    assert_ne!(
        ok,
        0,
        "IsProcessInJob failed: {}",
        std::io::Error::last_os_error()
    );
    in_job != 0
}

#[cfg(windows)]
fn pid(value: &Value) -> u32 {
    u32::try_from(value.as_u64().expect("helper must report a numeric pid")).unwrap()
}

/// The helper arguments of the job-tree scenario both tests below launch.
#[cfg(windows)]
fn job_tree_arguments() -> Vec<OsString> {
    vec!["job-tree".into(), "30000".into()]
}

/// Shared by the top-level and the nested-job tests: the root exits first and
/// cancel must still reach both held descendants through the job. `spec`
/// launches the helper with [`job_tree_arguments`].
#[cfg(windows)]
async fn job_cancel_kills_tree_after_root_exits(spec: ProgramSpec) {
    let mut handle = SubprocessExecutor::spawn_spec(&spec, Duration::from_secs(10))
        .await
        .unwrap();
    let (stdout, _) = lines(&mut handle, 1, 0).await;
    let tree: Value = serde_json::from_str(&stdout[0]).unwrap();
    // Both descendants hold for 30 s, so these PIDs still name them here.
    let child = open_waitable(pid(&tree["child"]));
    let grandchild = open_waitable(pid(&tree["grandchild"]));
    // Polled, not wait(): wait() would itself stop the surviving descendants
    // (see windows_wait_*), and this test needs them alive for cancel().
    tokio::time::timeout(Duration::from_secs(10), async {
        while !handle.try_poll_exit() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the root must exit on its own; no sleep-as-proof");
    assert_eq!(handle.exit_code(), Some(0));
    assert!(
        !gone_within(&child, Duration::ZERO) && !gone_within(&grandchild, Duration::ZERO),
        "descendants must outlive the root, so the root really exited first"
    );
    assert!(
        handle.job().active_processes().unwrap() >= 2,
        "the job must still own the root's live descendants"
    );
    assert!(
        handle.job().contains(grandchild.as_handle()).unwrap(),
        "the grandchild must be in the root's job"
    );
    handle
        .cancel()
        .await
        .expect("cancel after root exit must terminate the job and observe it empty");
    // Zero-timeout checks: a clean cancel means every member it stopped has
    // already exited when it returns, not that it will within some bound.
    assert!(
        gone_within(&child, Duration::ZERO),
        "the child must already be signalled when cancel returns"
    );
    assert!(
        gone_within(&grandchild, Duration::ZERO),
        "the grandchild must already be signalled when cancel returns"
    );
    assert_eq!(
        handle.job().active_processes().unwrap(),
        0,
        "a clean cancel leaves no live job member"
    );
}

#[cfg(windows)]
#[tokio::test]
async fn windows_job_cancel_kills_tree_after_root_exits() {
    let helper = helper();
    job_cancel_kills_tree_after_root_exits(helper.spec(job_tree_arguments(), Vec::new())).await;
}

#[cfg(windows)]
#[tokio::test]
async fn windows_job_refuses_breakaway() {
    let helper = helper();
    let spec = helper.spec(vec!["breakaway".into(), "30000".into()], Vec::new());
    let mut handle = SubprocessExecutor::spawn_spec(&spec, Duration::from_secs(10))
        .await
        .unwrap();
    let (stdout, _) = lines(&mut handle, 1, 0).await;
    let attempt: Value = serde_json::from_str(&stdout[0]).unwrap();
    let (branch, escaped) = match attempt["breakaway"].as_str() {
        Some("denied") => {
            assert_eq!(
                attempt["code"], 5,
                "denied branch: breakaway must fail with ERROR_ACCESS_DENIED"
            );
            // An ambient job around the test process (present on this host)
            // can deny breakaway too, so the denial alone does not prove the
            // engine job's limits: the root that asked must be in that job.
            // The root holds for 30 s, so its PID still names it here.
            let root = open_waitable(pid(&attempt["root"]));
            assert!(
                handle.job().contains(root.as_handle()).unwrap(),
                "denied branch: the helper root must be a member of the engine job"
            );
            ("denied", None)
        }
        Some("spawned") => {
            // The would-be escapee holds for 30 s, so its PID still names it.
            let process = open_terminable(pid(&attempt["pid"]));
            let contained = handle.job().contains(process.as_handle());
            if !matches!(contained, Ok(true)) {
                // Outside the job (or unknown), nothing the engine does is
                // proven to reach it: kill it here so a failing run leaks no
                // process.
                terminate(&process);
                panic!(
                    "spawned branch: a CREATE_BREAKAWAY_FROM_JOB child must stay in the job: {contained:?}"
                );
            }
            ("spawned", Some(process))
        }
        _ => panic!("unexpected breakaway record: {attempt}"),
    };
    handle.cancel().await.unwrap_or_else(|error| {
        panic!("{branch} branch: cancel must observe the job empty: {error}")
    });
    if let Some(process) = &escaped {
        assert!(
            gone_within(process, Duration::ZERO),
            "{branch} branch: cancel must kill the would-be escapee before it returns"
        );
    }
    assert_eq!(
        handle.job().active_processes().unwrap(),
        0,
        "{branch} branch: no job member may survive cancel"
    );
}

#[cfg(windows)]
#[tokio::test]
async fn windows_suspended_bounded_launch_preserves_literal_argv() {
    let helper = helper();
    // The same literal values as the typed launch test, through the bounded
    // (suspended, then job-assigned and resumed) entry point.
    let values = [
        "space argument",
        "Ω 空",
        "; touch injected-marker",
        "$(touch injected-marker)",
        "& echo injected>injected-marker",
        "C:\\native\\path with spaces",
        "a\"quoted\\value",
    ];
    let arguments = std::iter::once(OsString::from("snapshot"))
        .chain(values.iter().map(OsString::from))
        .collect();
    let spec = helper.spec(arguments, Vec::new());
    let mut handle =
        SubprocessExecutor::spawn_bounded(&spec, Duration::from_secs(10), OutputProtocol::Text)
            .await
            .unwrap();
    let mut stdout = handle.take_stdout().unwrap();
    let completion = tokio::time::timeout(Duration::from_secs(15), handle.wait())
        .await
        .expect("wait() must be bounded by the timeout and the stop grace")
        .unwrap();
    assert_eq!(completion.exit_code, Some(0));
    let record = tokio::time::timeout(Duration::from_secs(10), stdout.recv())
        .await
        .expect("the snapshot record must actually arrive; no sleep-as-proof")
        .expect("the helper must emit its snapshot record");
    assert!(!record.truncated);
    let actual: Value = serde_json::from_str(record.text()).unwrap();
    assert_eq!(
        actual["arguments"],
        json!(values),
        "a resumed suspended launch must keep native argv literal"
    );
}

#[cfg(windows)]
#[tokio::test]
async fn windows_nested_job_inside_outer_job() {
    if std::env::var_os("VFA_NESTED_JOB_CHILD").is_some_and(|value| value == "1") {
        assert!(
            current_process_in_any_job(),
            "the inner role must run inside the outer job"
        );
        // The outer role compiled the helper; the inner role only launches it.
        let variable = |name: &str| {
            PathBuf::from(
                std::env::var_os(name).unwrap_or_else(|| panic!("the outer role must pass {name}")),
            )
        };
        let executable = variable("VFA_NESTED_JOB_HELPER");
        let cwd = variable("VFA_NESTED_JOB_CWD");
        // The same explicit loader context as `Helper::spec`.
        let environment = std::env::var_os("SystemRoot")
            .map(|root| vec![(OsString::from("SystemRoot"), root)])
            .unwrap_or_default();
        let spec = ProgramSpec::resolve(&executable, job_tree_arguments(), &cwd, environment)
            .expect("the outer role's helper must be admitted");
        job_cancel_kills_tree_after_root_exits(spec).await;
        return;
    }
    // Compile the helper here, before the outer job exists, not in the inner
    // role. rustc runs link.exe, which can start a long-lived VCTIP.EXE
    // (MSVC telemetry) that outlives the compile; inside the outer job (which
    // refuses breakaway) that process would keep the job non-empty and fail
    // `outer.wait_empty` below for a reason unrelated to the engine. The
    // inner role still launches, contains and cancels the same helper tree
    // inside its own nested job, so nothing the test proves is weakened.
    // `helper` (and its temp directory) lives until the end of this test.
    let helper = helper();
    let mut command = tokio::process::Command::new(std::env::current_exe().unwrap());
    command
        .args([
            "windows_nested_job_inside_outer_job",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("VFA_NESTED_JOB_CHILD", "1")
        .env("VFA_NESTED_JOB_HELPER", &helper.executable)
        .env("VFA_NESTED_JOB_CWD", &helper.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // The outer job comes from the same launcher, so it refuses breakaway too.
    let (child, outer): (tokio::process::Child, WindowsJob) = spawn_contained(&mut command, 0)
        .await
        .expect("the outer role must launch inside its own job");
    // The unreaped tokio Child keeps this PID bound to the inner role.
    let inner = open_waitable(child.id().expect("an unreaped child has a pid"));
    assert!(
        outer.contains(inner.as_handle()).unwrap(),
        "the inner role must be a member of the outer job"
    );
    let output =
        match tokio::time::timeout(Duration::from_secs(180), child.wait_with_output()).await {
            Ok(output) => output.expect("the inner role's output must be collected"),
            Err(_) => {
                let _ = outer.terminate(JOB_TERMINATE_EXIT_CODE);
                panic!("the nested inner role must finish within 180 s");
            }
        };
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "the nested inner role failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout.contains("test result: ok. 1 passed;"),
        "exactly one inner test must run; a filtered-out run cannot pass vacuously:\n{stdout}"
    );
    outer
        .wait_empty(JOB_EMPTY_BOUND)
        .await
        .expect("the inner nested job's members must be gone from the outer job too");
}

/// Reads the helper's Windows-only `descendant <pid>` stderr record and opens
/// the descendant while it still holds (30 s), so the PID names it. The
/// record can carry heartbeat dots in front, never inside.
#[cfg(windows)]
async fn bounded_descendant(handle: &mut BoundedOutputHandle) -> OwnedHandle {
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
    open_waitable(pid)
}

/// The helper's Windows root record.
#[cfg(windows)]
struct RootRecord {
    pid: u32,
    /// The root's own stdout and stderr handle values; they mean something
    /// only inside that process.
    output: [usize; 2],
}

/// Reads `descendant-started`, then `root <pid> stdout <handle> stderr <handle>`.
#[cfg(windows)]
async fn root_record(stdout: &mut tokio::sync::mpsc::Receiver<OutputRecord>) -> RootRecord {
    let mut next = async || {
        tokio::time::timeout(Duration::from_secs(10), stdout.recv())
            .await
            .expect("the helper reports its root")
            .expect("stdout record")
            .text()
            .to_owned()
    };
    assert_eq!(next().await, "descendant-started");
    let record = next().await;
    let fields: Vec<&str> = record.split(' ').collect();
    let ["root", pid, "stdout", out, "stderr", err] = fields[..] else {
        panic!("unexpected root record: {record}");
    };
    RootRecord {
        pid: pid.parse().unwrap(),
        output: [out.parse().unwrap(), err.parse().unwrap()],
    }
}

/// The bounded path's Job Object stop, for a root that exits first while its
/// descendant inherits and holds both output pipes. Fails if the stop does
/// not terminate the job: the descendant then keeps the pipes open past the
/// stop grace (no EOF) and the job is never observed empty (JobDrain).
#[cfg(windows)]
async fn bounded_job_stop_reaches_pipe_holder_after_root_exits(requested: bool) {
    let helper = helper();
    let arguments = ["output-descendant", "30000", "0", "shared", "text"]
        .into_iter()
        .map(OsString::from)
        .collect();
    let spec = helper.spec(arguments, Vec::new());
    let timeout = if requested {
        Duration::from_secs(60)
    } else {
        Duration::from_secs(5)
    };
    let mut handle = SubprocessExecutor::spawn_bounded(&spec, timeout, OutputProtocol::Text)
        .await
        .unwrap();
    let descendant = bounded_descendant(&mut handle).await;
    let mut stdout = handle.take_stdout().unwrap();
    let root = root_record(&mut stdout).await.pid;
    drop(stdout);
    // The supervisor does not reap the root while the pipes are open and no
    // stop was sent, so its PID still names it here.
    let root = open_waitable(root);
    assert!(
        gone_within(&root, Duration::from_secs(3)),
        "the root must exit on its own first; no sleep-as-proof"
    );
    assert!(
        !gone_within(&descendant, Duration::ZERO),
        "the descendant must outlive the root and still hold the pipes"
    );
    if requested {
        handle.request_root_stop();
    }
    let completion = tokio::time::timeout(Duration::from_secs(30), handle.wait())
        .await
        .expect("wait() must be bounded by the timeout, the stop grace and the job drain")
        .unwrap();
    let expected = if requested {
        StopReason::Requested
    } else {
        StopReason::Timeout
    };
    assert_eq!(completion.stop_reason, Some(expected));
    assert!(completion.root_wait_observed && completion.root_reaped);
    assert_eq!(
        completion.exit_code,
        Some(0),
        "the root exited on its own before the stop"
    );
    assert!(
        completion.stdout.eof && completion.stderr.eof,
        "the job stop must reach the pipe-holding descendant, so both pipes reach EOF"
    );
    assert_eq!(
        completion.io_error, None,
        "the job stop must succeed and the job must be observed empty"
    );
    assert!(completion.descendant_cleanup_verified);
    assert!(
        gone_within(&descendant, Duration::ZERO),
        "the job stop must kill the descendant, which is already signalled at return"
    );
}

#[cfg(windows)]
#[tokio::test]
async fn windows_bounded_requested_stop_kills_job_after_root_exits() {
    bounded_job_stop_reaches_pipe_holder_after_root_exits(true).await;
}

#[cfg(windows)]
#[tokio::test]
async fn windows_bounded_timeout_kills_job_after_root_exits() {
    bounded_job_stop_reaches_pipe_holder_after_root_exits(false).await;
}

/// Copies the live root's stdout and stderr write ends into this process.
/// This process is not in the engine's job, so no job stop closes the copies.
#[cfg(windows)]
fn duplicate_output(root: &RootRecord) -> [OwnedHandle; 2] {
    let process = open_process(root.pid, PROCESS_DUP_HANDLE);
    root.output.map(|value| {
        let mut copy = std::ptr::null_mut();
        // SAFETY: `process` is a live owned handle opened with
        // PROCESS_DUP_HANDLE; GetCurrentProcess returns a pseudo-handle that
        // needs no close. `value` is only looked up in the root's own handle
        // table, never dereferenced here, and the call fails if it names
        // nothing. `copy` is a live, writable HANDLE. On success it is a new
        // handle of this process, and the OwnedHandle is its sole owner, so it
        // is closed exactly once. Not inheritable: no process another test
        // starts can hold the pipe too.
        unsafe {
            let ok = DuplicateHandle(
                process.as_raw_handle(),
                value as _,
                GetCurrentProcess(),
                &mut copy,
                0,
                FALSE,
                DUPLICATE_SAME_ACCESS,
            );
            assert_ne!(
                ok,
                0,
                "DuplicateHandle failed: {}",
                std::io::Error::last_os_error()
            );
            OwnedHandle::from_raw_handle(copy)
        }
    })
}

/// One timed-out run of a root and descendant that both live past the timeout.
/// Both output pipes are duplicated out of the root; `hold` keeps the copies
/// open until wait() has returned, otherwise they are closed before the
/// timeout. Everything the two runs share is asserted here.
#[cfg(windows)]
async fn timeout_with_duplicated_output(
    helper: &Helper,
    hold: bool,
) -> (std::sync::Arc<OutputCompletion>, Duration) {
    let arguments = ["output-descendant", "30000", "30000", "shared", "text"]
        .into_iter()
        .map(OsString::from)
        .collect();
    let spec = helper.spec(arguments, Vec::new());
    let started = std::time::Instant::now();
    let mut handle =
        SubprocessExecutor::spawn_bounded(&spec, ABANDONED_PIPE_TIMEOUT, OutputProtocol::Text)
            .await
            .unwrap();
    let descendant = bounded_descendant(&mut handle).await;
    let mut stdout = handle.take_stdout().unwrap();
    let record = root_record(&mut stdout).await;
    drop(stdout);
    let root = open_waitable(record.pid);
    // The open handle pins the PID, so the copies below come from this root.
    assert!(
        !gone_within(&root, Duration::ZERO),
        "the root must still run when its handles are copied"
    );
    let mut held = Some(duplicate_output(&record));
    if !hold {
        held = None;
    }
    assert!(
        !gone_within(&root, Duration::ZERO) && !gone_within(&descendant, Duration::ZERO),
        "both processes must still run when the timeout fires"
    );
    // Generous for a busy host; the contract's own bound is the timeout plus
    // the stop grace and JOB_EMPTY_BOUND.
    let completion = tokio::time::timeout(Duration::from_secs(30), handle.wait())
        .await
        .expect("wait() must be bounded although a pipe is still held")
        .unwrap();
    let elapsed = started.elapsed();
    // A guard against an edit of this function only, true by construction:
    // the copies outlived wait(), or were never held during it.
    assert_eq!(held.is_some(), hold);
    drop(held);
    assert_eq!(completion.stop_reason, Some(StopReason::Timeout));
    assert!(completion.root_wait_observed && completion.root_reaped);
    assert_eq!(
        completion.io_error, None,
        "the job stop must succeed and the job must be observed empty"
    );
    // So any remaining pipe holder is outside the job.
    assert!(gone_within(&root, Duration::ZERO) && gone_within(&descendant, Duration::ZERO));
    (completion, elapsed)
}

/// Long enough for a loaded host to launch the tree, read its records and copy
/// the handles before the timeout fires.
#[cfg(windows)]
const ABANDONED_PIPE_TIMEOUT: Duration = Duration::from_secs(10);

/// Windows counterpart of the escaped-descendant cases in
/// tests/output_budget.rs: no process leaves the job, so the pipes' write ends
/// are held by this test process, outside it. The job stop reaches every
/// member and still cannot close them: wait() ends after the stop grace, both
/// pipes report no EOF, and descendant cleanup is not verified although the
/// job was observed empty. The control releases the copies before the timeout,
/// so only the held pipes can explain the difference.
#[cfg(windows)]
#[tokio::test]
async fn windows_pipes_held_outside_the_job_are_abandoned_and_unverified() {
    let helper = helper();
    let (control, elapsed) = timeout_with_duplicated_output(&helper, false).await;
    assert!(control.stdout.eof && control.stderr.eof);
    assert!(control.descendant_cleanup_verified);
    assert!(elapsed >= ABANDONED_PIPE_TIMEOUT, "{elapsed:?}");

    let (abandoned, elapsed) = timeout_with_duplicated_output(&helper, true).await;
    assert!(
        !abandoned.stdout.eof && !abandoned.stderr.eof,
        "an abandoned pipe never reports EOF: stdout {}, stderr {}, verified {}, {elapsed:?}",
        abandoned.stdout.eof,
        abandoned.stderr.eof,
        abandoned.descendant_cleanup_verified
    );
    assert!(
        !abandoned.descendant_cleanup_verified,
        "a pipe holder outside the job leaves the cleanup unverified"
    );
    assert!(
        elapsed >= ABANDONED_PIPE_TIMEOUT + STOP_DRAIN_GRACE,
        "a lower bound that includes launch time: timeout plus the stop grace, {elapsed:?}"
    );
}

/// wait_empty must report a live member, not only accept an empty job: the
/// member is assigned but never terminated before the first wait.
#[cfg(windows)]
#[tokio::test]
async fn windows_job_wait_empty_reports_a_live_member() {
    let helper = helper();
    let mut child = std::process::Command::new(&helper.executable)
        .args(["output-hold", "30000"])
        .current_dir(&helper.cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let job = WindowsJob::new().unwrap();
    if let Err(error) = job.assign(child.as_handle()) {
        let _ = child.kill();
        let _ = child.wait();
        panic!("cannot assign the held helper to a job: {error}");
    }
    // From here a failing assertion drops `job`, and KILL_ON_JOB_CLOSE kills
    // the held member, so nothing leaks.
    match job.wait_empty(Duration::from_millis(300)).await {
        Err(WindowsJobError::NotEmpty {
            active,
            unsignalled,
        }) => {
            assert!(active >= 1, "a live member must be counted: {active}");
            assert!(
                unsignalled >= 1,
                "the live member must be pinned and unsignalled: {unsignalled}"
            );
        }
        other => panic!("a job with a live member must not be observed empty: {other:?}"),
    }
    assert!(
        child.try_wait().unwrap().is_none(),
        "wait_empty must only observe; the member must still be alive"
    );
    job.terminate(JOB_TERMINATE_EXIT_CODE).unwrap();
    job.wait_empty(JOB_EMPTY_BOUND)
        .await
        .expect("a terminated job must be observed empty within the bound");
    let status = child.wait().unwrap();
    assert_eq!(
        status.code(),
        Some(JOB_TERMINATE_EXIT_CODE as i32),
        "the member must carry the engine's distinctive job-stop exit code"
    );
}

#[cfg(windows)]
fn exit_code_of(process: &OwnedHandle) -> u32 {
    let mut code = 0u32;
    // SAFETY: `process` is a live owned handle opened with
    // PROCESS_QUERY_LIMITED_INFORMATION and borrowed for the whole call, and
    // `code` is a writable u32 that outlives it.
    let queried = unsafe { GetExitCodeProcess(process.as_raw_handle(), &mut code) };
    assert_ne!(
        queried,
        0,
        "GetExitCodeProcess failed: {}",
        std::io::Error::last_os_error()
    );
    code
}

/// The `job-orphan` root and its held descendant, opened while the root waits
/// for its release, so both PIDs still name them; then the root is released.
#[cfg(windows)]
struct Orphan {
    root: OwnedHandle,
    descendant: OwnedHandle,
}

#[cfg(windows)]
fn open_orphan_and_release(helper: &process_cases::Helper, record: &str) -> Orphan {
    let tree: Value = serde_json::from_str(record).unwrap();
    // The root waits for the release file and the descendant holds for 30 s,
    // so both PIDs still name them here.
    let orphan = Orphan {
        root: open_waitable(pid(&tree["root"])),
        descendant: open_waitable(pid(&tree["descendant"])),
    };
    assert!(
        !gone_within(&orphan.descendant, Duration::ZERO),
        "the descendant must be alive before the root is released"
    );
    std::fs::write(helper.cwd.join("job-orphan-release"), b"release").unwrap();
    assert!(
        gone_within(&orphan.root, Duration::from_secs(10)),
        "the released root must exit on its own first; no sleep-as-proof"
    );
    orphan
}

/// The descendant outlived the root and was then stopped through the job:
/// it is already signalled when the observing call returns (a zero-timeout
/// check, not a bounded wait) and carries the job-stop exit code, not the 0
/// it would return after its 30 s hold.
#[cfg(windows)]
fn assert_stopped_through_job(orphan: &Orphan) {
    assert_eq!(exit_code_of(&orphan.root), 0, "the root exits on its own");
    assert!(
        gone_within(&orphan.descendant, Duration::ZERO),
        "the descendant that outlived the root must already be signalled at return"
    );
    assert_eq!(
        exit_code_of(&orphan.descendant),
        JOB_TERMINATE_EXIT_CODE,
        "the descendant must be stopped by the job, not by its own exit"
    );
}

/// A bounded run whose root exits first, on its own, with no stop, while a
/// descendant that does not hold the pipes outlives it: the completion stops
/// that descendant through the job and observes the job empty (task 2.3
/// Negative: root-first exit leaves no unobserved live descendant).
#[cfg(windows)]
#[tokio::test]
async fn windows_bounded_natural_root_first_exit_stops_and_observes_descendants() {
    let helper = helper();
    let spec = helper.spec(vec!["job-orphan".into(), "30000".into()], Vec::new());
    let mut handle =
        SubprocessExecutor::spawn_bounded(&spec, Duration::from_secs(60), OutputProtocol::Text)
            .await
            .unwrap();
    let mut stdout = handle.take_stdout().unwrap();
    let record = tokio::time::timeout(Duration::from_secs(10), stdout.recv())
        .await
        .expect("the helper reports its root and descendant; no sleep-as-proof")
        .expect("stdout record")
        .text()
        .to_owned();
    let orphan = open_orphan_and_release(&helper, &record);
    let completion = tokio::time::timeout(Duration::from_secs(20), handle.wait())
        .await
        .expect("wait() must be bounded by the pipes' EOF and the job drain")
        .unwrap();
    assert_eq!(completion.stop_reason, None, "no stop was requested");
    assert_eq!(completion.exit_code, Some(0));
    assert!(completion.root_wait_observed && completion.root_reaped);
    assert!(
        completion.stdout.eof && completion.stderr.eof,
        "the descendant does not hold the pipes"
    );
    assert_eq!(
        completion.io_error, None,
        "the job must be stopped and observed empty"
    );
    assert!(
        completion.descendant_cleanup_verified,
        "a reaped root and an observed-empty job verify the cleanup"
    );
    assert_stopped_through_job(&orphan);
}

/// The same root-first tree through `SubprocessHandle::wait()`: it returns the
/// root's code only after stopping the surviving descendant through the job
/// and observing the job empty.
#[cfg(windows)]
#[tokio::test]
async fn windows_wait_stops_and_observes_descendants_after_root_first_exit() {
    let helper = helper();
    let spec = helper.spec(vec!["job-orphan".into(), "30000".into()], Vec::new());
    let mut handle = SubprocessExecutor::spawn_spec(&spec, Duration::from_secs(60))
        .await
        .unwrap();
    let (stdout, _) = lines(&mut handle, 1, 0).await;
    let orphan = open_orphan_and_release(&helper, &stdout[0]);
    let code = tokio::time::timeout(Duration::from_secs(20), handle.wait())
        .await
        .expect("wait() must be bounded by the root and the job drain")
        .expect("wait() must stop the surviving descendant and observe the job empty");
    assert_eq!(code, 0);
    assert_stopped_through_job(&orphan);
    assert_eq!(
        handle.job().active_processes().unwrap(),
        0,
        "no job member may survive wait()"
    );
}
