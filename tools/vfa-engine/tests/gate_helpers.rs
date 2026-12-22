//! Gate launches through the helper resolver (design D5; the launch wiring
//! half of task 5.4, not its trust or authorization half).
//!
//! `npm` and `node` gates run the installed Node and npm for real through
//! `SubprocessRunner::with_helpers`, so no test mutates the process PATH. Node
//! is required, never skipped or installed.
//!
//! `helper_launch` and the resolver are tested on every OS. Only Windows routes
//! a gate's `node` and `npm` through them, so the tests that prove a runner
//! used the resolver are Windows-only; elsewhere the `unix_*` tests prove the
//! runner keeps the bare-name PATH launch that Node shim managers rely on.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::Duration;

use vfa_engine::engine::helper_runtime::{
    admissible_environment, helper_launch, node_script_path, resolve_node, resolve_npm_cli, Helper,
    HelperErrorKind, HelperSearch, HelperSettings,
};
use vfa_engine::gates::executor::{GateRunner, SubprocessRunner};
use vfa_engine::models::gate::{DagGateStatus, GateDefinition};
use vfa_engine::security::redact::sanitized_child_env;
use vfa_engine::subprocess::program::ProgramSpec;

#[cfg(windows)]
const NODE: &str = "node.exe";
#[cfg(not(windows))]
const NODE: &str = "node";

const NODE_REQUIRED: &str = "installed Node is required; never skip or install";

/// The first process PATH entry that holds node, as written there.
fn node_path_entry() -> PathBuf {
    let path = std::env::var_os("PATH").expect(NODE_REQUIRED);
    std::env::split_paths(&path)
        .find(|entry| entry.is_absolute() && entry.join(NODE).is_file())
        .expect(NODE_REQUIRED)
}

/// A search holding only the PATH entry that holds node. npm resolves beside
/// it (nvm, the CI tool cache) or through that entry's `npm` link (Debian).
fn node_search() -> HelperSearch {
    HelperSearch::new(Some(std::env::join_paths([node_path_entry()]).unwrap()))
}

fn empty_search(dir: &Path) -> HelperSearch {
    HelperSearch::new(Some(std::env::join_paths([dir]).unwrap()))
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}

fn gate(name: &str, command: &str, args: &[&str]) -> GateDefinition {
    GateDefinition {
        name: name.to_string(),
        command: command.to_string(),
        args: strings(args),
        dependencies: Vec::new(),
        timeout: Duration::from_secs(120),
        description: String::new(),
    }
}

/// A temp package whose scripts write marker files or exit with a code.
fn probe_package() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    std::fs::write(
        temp.path().join("package.json"),
        r#"{"name":"gate-probe","version":"1.0.0","private":true,"scripts":{
            "ok":"node -e \"require('fs').writeFileSync('ok-ran.txt','x')\"",
            "three":"node -e \"process.exit(3)\"",
            "mark":"node -e \"require('fs').writeFileSync('mark-ran.txt','x')\""
        }}"#,
    )
    .unwrap();
    temp
}

#[test]
fn helper_launch_maps_node_and_npm_and_leaves_other_commands() {
    let search = node_search();
    let settings = HelperSettings::default();
    let cwd = tempfile::tempdir().unwrap();
    let node = resolve_node(&search, &settings).expect(NODE_REQUIRED);
    let cli = resolve_npm_cli(&node, &search, &settings).expect("npm ships with Node");
    let plain_cli = node_script_path(cli.path()).unwrap().into_os_string();

    let spec = helper_launch(
        "node",
        &strings(&["scripts/x.mjs", "--flag"]),
        cwd.path(),
        &search,
        &settings,
        vec![],
    )
    .unwrap()
    .expect("node is launched through the resolver");
    assert_eq!(spec.executable(), node.path());
    assert_eq!(spec.arguments(), ["scripts/x.mjs", "--flag"]);

    for args in [
        vec!["run", "probe"],
        vec!["test"],
        vec!["run", "a", "--", "b"],
    ] {
        let spec = helper_launch(
            "npm",
            &strings(&args),
            cwd.path(),
            &search,
            &settings,
            vec![],
        )
        .unwrap()
        .expect("npm is launched through the resolver");
        assert_eq!(spec.executable(), node.path());
        let mut expected = vec![plain_cli.clone()];
        expected.extend(args.iter().map(OsString::from));
        assert_eq!(spec.arguments(), expected.as_slice(), "{args:?}");
    }

    // Any other command, compared exactly, is left to the caller; nothing is
    // resolved for it (the empty search would fail any resolution).
    let empty = tempfile::tempdir().unwrap();
    for command in [
        "echo",
        "npm.cmd",
        "node.exe",
        "NPM",
        "Node",
        " npm",
        "/usr/bin/npm",
        "",
    ] {
        let launch = helper_launch(
            command,
            &strings(&["run", "x"]),
            cwd.path(),
            &empty_search(empty.path()),
            &settings,
            vec![],
        )
        .unwrap_or_else(|error| panic!("{command:?}: {error}"));
        assert!(launch.is_none(), "{command:?}");
    }
}

#[test]
fn npm_arguments_with_line_breaks_are_refused_before_resolution() {
    let empty = tempfile::tempdir().unwrap();
    let cwd = tempfile::tempdir().unwrap();
    for args in [
        vec!["run", "x\ny"],
        vec!["run", "ok", "--", "a\r"],
        vec!["test\r\n"],
    ] {
        let error = helper_launch(
            "npm",
            &strings(&args),
            cwd.path(),
            &empty_search(empty.path()),
            &HelperSettings::default(),
            vec![],
        )
        .expect_err("a line break reached npm");
        assert_eq!(error.helper(), Helper::NpmCli, "{args:?}");
        assert!(
            matches!(error.kind(), HelperErrorKind::Refused { reason } if reason.contains("line feed")),
            "{args:?}: {error}"
        );
    }
}

#[test]
fn missing_node_is_an_actionable_error_for_node_and_npm() {
    let empty = tempfile::tempdir().unwrap();
    let cwd = tempfile::tempdir().unwrap();
    for command in ["node", "npm"] {
        let error = helper_launch(
            command,
            &strings(&["run", "x"]),
            cwd.path(),
            &empty_search(empty.path()),
            &HelperSettings::default(),
            vec![],
        )
        .expect_err(command);
        assert_eq!(error.helper(), Helper::Node, "{command}");
        assert!(matches!(error.kind(), HelperErrorKind::NotFound));
        assert!(error.to_string().contains("Install Node.js yourself"));
    }
}

#[test]
fn admissible_environment_keeps_only_names_program_spec_admits() {
    let kept = admissible_environment([
        (OsString::from("VFA_PLAIN"), OsString::from("1")),
        (OsString::from("ProgramFiles(x86)"), OsString::from("C:\\x")),
        (OsString::from("=C:"), OsString::from("C:\\")),
        (OsString::from("1BAD"), OsString::from("x")),
        (OsString::from(""), OsString::from("x")),
        (OsString::from("A-B"), OsString::from("x")),
        (OsString::from("VFA_PROBE_TOKEN"), OsString::from("secret")),
        (OsString::from("NUL_VALUE"), OsString::from("a\0b")),
        (OsString::from("_UNDER"), OsString::from("2")),
        (OsString::from("Vfa_Dup"), OsString::from("first")),
        (OsString::from("VFA_DUP"), OsString::from("second")),
    ]);
    let mut expected = vec![
        (OsString::from("VFA_PLAIN"), OsString::from("1")),
        (OsString::from("_UNDER"), OsString::from("2")),
        (OsString::from("Vfa_Dup"), OsString::from("first")),
    ];
    if !cfg!(windows) {
        // Names are case-sensitive off Windows: both are distinct variables.
        expected.push((OsString::from("VFA_DUP"), OsString::from("second")));
    }
    assert_eq!(kept, expected);

    // The real filtered process environment is admitted as a whole.
    let node = resolve_node(&node_search(), &HelperSettings::default()).expect(NODE_REQUIRED);
    let cwd = tempfile::tempdir().unwrap();
    let environment = admissible_environment(sanitized_child_env());
    assert!(environment
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("PATH")));
    assert!(!environment
        .iter()
        .any(|(name, _)| name.as_os_str() == OsStr::new("ProgramFiles(x86)")));
    ProgramSpec::resolve(node.path(), vec![], cwd.path(), environment)
        .expect("ProgramSpec admits the admissible process environment");
}

#[tokio::test]
async fn npm_gates_run_for_real_and_report_their_exit_codes() {
    let package = probe_package();
    let runner = SubprocessRunner::with_helpers(node_search(), HelperSettings::default());

    let result = runner
        .run(&gate("ok", "npm", &["run", "ok"]), package.path())
        .await;
    assert_eq!(result.status, DagGateStatus::Passed, "{}", result.output);
    assert_eq!(result.exit_code, Some(0));
    assert!(package.path().join("ok-ran.txt").is_file());

    let result = runner
        .run(&gate("three", "npm", &["run", "three"]), package.path())
        .await;
    assert_eq!(result.status, DagGateStatus::Failed, "{}", result.output);
    assert_eq!(result.exit_code, Some(3));
}

#[cfg(windows)]
#[tokio::test]
async fn node_gate_runs_through_the_resolver() {
    let package = probe_package();
    let runner = SubprocessRunner::with_helpers(node_search(), HelperSettings::default());
    let result = runner
        .run(
            &gate(
                "node",
                "node",
                &["-e", "require('fs').writeFileSync('node-ran.txt','x')"],
            ),
            package.path(),
        )
        .await;
    assert_eq!(result.status, DagGateStatus::Passed, "{}", result.output);
    assert_eq!(result.exit_code, Some(0));
    assert!(package.path().join("node-ran.txt").is_file());
}

#[cfg(windows)]
#[tokio::test]
async fn gate_without_node_fails_actionably_and_starts_nothing() {
    let package = probe_package();
    let empty = tempfile::tempdir().unwrap();
    let runner =
        SubprocessRunner::with_helpers(empty_search(empty.path()), HelperSettings::default());
    let result = runner
        .run(&gate("mark", "npm", &["run", "mark"]), package.path())
        .await;
    assert_eq!(result.status, DagGateStatus::Failed);
    assert_eq!(result.exit_code, None);
    for expected in [
        "Node.js (node) is required",
        "Install Node.js yourself",
        "Nothing is downloaded or installed",
    ] {
        assert!(result.output.contains(expected), "{}", result.output);
    }
    // A bare-name fallback would have run the script and left this marker.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!package.path().join("mark-ran.txt").exists());

    // A refused argument starts nothing either.
    let runner = SubprocessRunner::with_helpers(node_search(), HelperSettings::default());
    let result = runner
        .run(
            &gate("mark", "npm", &["run", "mark", "--", "a\nb"]),
            package.path(),
        )
        .await;
    assert_eq!(result.status, DagGateStatus::Failed);
    assert_eq!(result.exit_code, None);
    assert!(result.output.contains("line feed"), "{}", result.output);
    assert!(!package.path().join("mark-ran.txt").exists());
}

#[tokio::test]
async fn a_missing_working_directory_is_not_blamed_on_node() {
    let gone = tempfile::tempdir()
        .unwrap()
        .path()
        .join("no-such-workspace");
    // Node resolves fine here, so a Node-install remedy would be wrong advice.
    let runner = SubprocessRunner::with_helpers(node_search(), HelperSettings::default());
    for (command, args) in [("npm", &["run", "ok"][..]), ("node", &["-e", "0"][..])] {
        let result = runner.run(&gate("cwd", command, args), &gone).await;
        assert_eq!(result.status, DagGateStatus::Failed, "{command}");
        assert_eq!(result.exit_code, None, "{command}");
        assert!(
            result.output.starts_with("failed to spawn:")
                && result.output.contains("working directory"),
            "{command}: {}",
            result.output
        );
        assert!(
            !result.output.contains("Install Node.js"),
            "{command}: {}",
            result.output
        );
    }
    // A file where the workspace should be is refused the same way.
    let package = probe_package();
    let file = package.path().join("package.json");
    let result = runner.run(&gate("cwd", "node", &["-e", "0"]), &file).await;
    assert_eq!(result.status, DagGateStatus::Failed);
    assert!(
        result.output.contains("not a directory"),
        "{}",
        result.output
    );
}

#[tokio::test]
async fn a_relative_working_directory_is_resolved_against_the_current_directory() {
    // `vfa-tui --workspace .` hands the engine a relative workspace.
    let runner = SubprocessRunner::with_helpers(node_search(), HelperSettings::default());
    let probe = format!("vfa-relative-cwd-{}.txt", std::process::id());
    let script = format!("require('fs').writeFileSync('{probe}', process.cwd())");
    let result = runner
        .run(&gate("relative", "node", &["-e", &script]), Path::new("."))
        .await;
    assert_eq!(result.status, DagGateStatus::Passed, "{}", result.output);
    let written = std::env::current_dir().unwrap().join(&probe);
    let reported =
        std::fs::read_to_string(&written).expect("the gate ran in the current directory");
    std::fs::remove_file(&written).unwrap();
    assert_eq!(
        std::fs::canonicalize(&reported).unwrap(),
        std::fs::canonicalize(std::env::current_dir().unwrap()).unwrap()
    );
}

#[tokio::test]
async fn custom_gate_commands_keep_the_bare_name_launch() {
    let package = probe_package();
    let empty = tempfile::tempdir().unwrap();
    // The empty search would fail any helper resolution, so reaching the
    // bare-name launch shows the command was not routed through the resolver.
    let runner =
        SubprocessRunner::with_helpers(empty_search(empty.path()), HelperSettings::default());
    let result = runner
        .run(
            &gate("custom", "vfa-no-such-program-for-gate-tests", &["x"]),
            package.path(),
        )
        .await;
    assert_eq!(result.status, DagGateStatus::Failed);
    assert_eq!(result.exit_code, None);
    assert!(
        result.output.starts_with("failed to spawn:"),
        "{}",
        result.output
    );
}

/// Off Windows a `node` or `npm` gate never consults the helper search. With
/// an empty search a resolver-routed launch would fail with the helper error
/// and start nothing; the bare-name launch instead starts whatever PATH names
/// (an exit code) or fails to spawn it. Needs no Node, so it also proves the
/// routing on a host without one.
#[cfg(not(windows))]
#[tokio::test]
async fn unix_node_and_npm_gates_never_consult_the_helper_search() {
    let package = probe_package();
    let empty = tempfile::tempdir().unwrap();
    let runner =
        SubprocessRunner::with_helpers(empty_search(empty.path()), HelperSettings::default());
    for (command, args) in [("node", &["-e", "0"][..]), ("npm", &["--version"][..])] {
        let result = runner
            .run(&gate("bare", command, args), package.path())
            .await;
        assert!(
            !result.output.contains("is required but")
                && !result.output.contains("Install Node.js"),
            "{command} was routed through the resolver: {}",
            result.output
        );
        assert!(
            result.exit_code.is_some() || result.output.starts_with("failed to spawn:"),
            "{command}: neither started nor a bare-name spawn failure: {:?} {}",
            result.exit_code,
            result.output
        );
    }
}

/// Off Windows `node` and `npm` gates run from the process PATH, as before the
/// resolver existed, even when the helper search is empty: shim managers
/// (asdf, nodenv, mise, Volta) need that PATH lookup and their argv[0].
#[cfg(not(windows))]
#[tokio::test]
async fn unix_node_and_npm_gates_run_from_path_with_an_empty_helper_search() {
    node_path_entry();
    let package = probe_package();
    let empty = tempfile::tempdir().unwrap();
    let runner =
        SubprocessRunner::with_helpers(empty_search(empty.path()), HelperSettings::default());
    let result = runner
        .run(
            &gate(
                "node",
                "node",
                &["-e", "require('fs').writeFileSync('node-ran.txt','x')"],
            ),
            package.path(),
        )
        .await;
    assert_eq!(result.status, DagGateStatus::Passed, "{}", result.output);
    assert_eq!(result.exit_code, Some(0));
    assert!(package.path().join("node-ran.txt").is_file());

    let result = runner
        .run(&gate("ok", "npm", &["run", "ok"]), package.path())
        .await;
    assert_eq!(result.status, DagGateStatus::Passed, "{}", result.output);
    assert_eq!(result.exit_code, Some(0));
    assert!(package.path().join("ok-ran.txt").is_file());
}
