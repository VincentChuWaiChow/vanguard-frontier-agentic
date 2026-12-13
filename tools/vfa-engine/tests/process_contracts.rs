//! Executable preparation contracts; not D7/native descendant or stream acceptance.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use vfa_engine::subprocess::{SubprocessExecutor, SubprocessHandle};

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

#[cfg(unix)]
#[test]
fn native_non_unicode_paths_and_arguments_are_preserved_but_json_fails() {
    process_cases::native_non_unicode_paths_and_arguments_are_preserved_but_json_fails();
}

#[cfg(windows)]
#[test]
fn windows_batch_files_are_not_admitted_as_shell_free_executables() {
    process_cases::windows_batch_files_are_not_admitted_as_shell_free_executables();
}

#[test]
fn finite_program_launch_preserves_literal_inputs_and_reaps_child() {
    process_cases::finite_launch_contracts(&helper());
}
