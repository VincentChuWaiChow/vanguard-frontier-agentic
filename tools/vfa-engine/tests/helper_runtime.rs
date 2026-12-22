//! Native helper resolution and launch specifications (task 4.4, design D5).
//!
//! Positive cases run the installed Node and npm for real through
//! `ProgramSpec` and `SubprocessExecutor::spawn_spec` (on Windows, the owned
//! Job launcher). Node is required, never skipped or installed. Real Python is
//! optional only on Windows, where a test without it prints an explicit SKIP.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use vfa_engine::engine::helper_runtime::{
    helper_environment, node_script_path, node_spec, npm_script_spec, resolve_node,
    resolve_npm_cli, resolve_python3, CandidateRejection, Helper, HelperErrorKind, HelperSearch,
    HelperSettings,
};
use vfa_engine::subprocess::program::{ProgramError, ProgramSpec};
use vfa_engine::subprocess::SubprocessExecutor;

#[cfg(windows)]
const NODE: &str = "node.exe";
#[cfg(not(windows))]
const NODE: &str = "node";

const NODE_REQUIRED: &str = "installed Node is required; never skip or install";
const RUN_LIMIT: Duration = Duration::from_secs(120);

/// The first process PATH entry that holds node, as written there (not canonical).
fn node_path_entry() -> PathBuf {
    let path = std::env::var_os("PATH").expect(NODE_REQUIRED);
    std::env::split_paths(&path)
        .find(|entry| entry.is_absolute() && entry.join(NODE).is_file())
        .expect(NODE_REQUIRED)
}

fn search(entries: &[&Path]) -> HelperSearch {
    HelperSearch::new(Some(std::env::join_paths(entries).unwrap()))
}

fn system_path_entries() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        let root = std::env::var_os("SystemRoot").expect("SystemRoot is set on Windows");
        vec![Path::new(&root).join("System32")]
    }
    #[cfg(not(windows))]
    {
        vec![PathBuf::from("/usr/bin"), PathBuf::from("/bin")]
    }
}

/// The filtered process environment, with PATH replaced by an explicit value.
fn child_environment(path: &[PathBuf]) -> Vec<(OsString, OsString)> {
    let path = std::env::join_paths(path).unwrap();
    let mut environment = helper_environment(
        std::env::vars_os().filter(|(name, _)| !name.eq_ignore_ascii_case("PATH")),
    );
    environment.push(("PATH".into(), path));
    environment
}

struct Ran {
    code: i32,
    stdout: Vec<String>,
    stderr: Vec<String>,
}

async fn run(spec: &ProgramSpec) -> Ran {
    let mut handle = SubprocessExecutor::spawn_spec(spec, RUN_LIMIT)
        .await
        .expect("spawn through the owned launcher");
    let code = handle
        .wait()
        .await
        .expect("child and its job observed done");
    // The readers end at pipe EOF, which the reaped root and empty job precede.
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let started = Instant::now();
    let mut quiet = 0;
    while quiet < 4 || started.elapsed() < Duration::from_millis(200) {
        let before = stdout.len() + stderr.len();
        while let Some(line) = handle.try_recv_stdout() {
            stdout.push(line.content);
        }
        while let Some(line) = handle.try_recv_stderr() {
            stderr.push(line.content);
        }
        quiet = if stdout.len() + stderr.len() == before {
            quiet + 1
        } else {
            0
        };
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    Ran {
        code,
        stdout,
        stderr,
    }
}

fn is_semver(line: &str) -> bool {
    let core = line.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = core.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

#[cfg(unix)]
fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}
#[cfg(not(unix))]
fn make_executable(_: &Path) {}

/// A regular file that admission accepts as an executable; never run.
fn fake_executable(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, b"not a real program").unwrap();
    make_executable(path);
}

#[tokio::test]
async fn node_resolves_from_an_explicit_path_value_and_runs() {
    let entry = node_path_entry();
    let empty = tempfile::tempdir().unwrap();
    let node = resolve_node(&search(&[empty.path(), &entry]), &HelperSettings::default())
        .expect(NODE_REQUIRED);
    assert_eq!(node.helper(), Helper::Node);
    assert_eq!(
        node.path(),
        std::fs::canonicalize(entry.join(NODE)).unwrap()
    );

    let spec = node_spec(
        node.path(),
        vec!["--version".into()],
        empty.path(),
        child_environment(&[entry]),
    )
    .unwrap();
    let ran = run(&spec).await;
    assert_eq!(ran.code, 0, "{:?}", ran.stderr);
    let version = ran.stdout.first().expect("node printed its version");
    assert!(
        version.strip_prefix('v').is_some_and(is_semver),
        "{version:?}"
    );
}

#[tokio::test]
async fn npm_cli_resolves_beside_node_and_reports_its_version() {
    let entry = node_path_entry();
    let node = resolve_node(&search(&[&entry]), &HelperSettings::default()).expect(NODE_REQUIRED);
    let cli = resolve_npm_cli(
        &node,
        &HelperSearch::from_process_path(),
        &HelperSettings::default(),
    )
    .expect("npm ships with Node");
    assert_eq!(cli.helper(), Helper::NpmCli);
    assert!(cli
        .path()
        .ends_with(Path::new("npm").join("bin").join("npm-cli.js")));

    let cwd = tempfile::tempdir().unwrap();
    let mut path = vec![entry];
    path.extend(system_path_entries());
    let spec = node_spec(
        node.path(),
        vec![
            node_script_path(cli.path()).unwrap().into_os_string(),
            "--version".into(),
        ],
        cwd.path(),
        child_environment(&path),
    )
    .unwrap();
    let ran = run(&spec).await;
    assert_eq!(ran.code, 0, "{:?}", ran.stderr);
    let version = ran.stdout.first().expect("npm printed its version");
    assert!(is_semver(version), "{version:?}");
}

#[tokio::test]
async fn npm_script_keeps_argv_and_unicode_cwd_identity() {
    let entry = node_path_entry();
    let node = resolve_node(&search(&[&entry]), &HelperSettings::default()).expect(NODE_REQUIRED);
    let cli = resolve_npm_cli(
        &node,
        &HelperSearch::from_process_path(),
        &HelperSettings::default(),
    )
    .expect("npm ships with Node");

    let temp = tempfile::tempdir().unwrap();
    let package = temp.path().join("pkg dir é 名");
    std::fs::create_dir(&package).unwrap();
    std::fs::write(
        package.join("package.json"),
        r#"{"name":"helper-probe","version":"1.0.0","private":true,"scripts":{"echo-argv":"node -e \"console.log(JSON.stringify({argv:process.argv.slice(1),cwd:process.cwd()}))\""}}"#,
    )
    .unwrap();
    let inputs = [
        "a b",
        "q\"uote",
        "x&y",
        "%PATH%",
        "c^d",
        "東京 é",
        "--prefix=elsewhere",
    ];
    let script_arguments: Vec<OsString> = inputs.iter().map(OsString::from).collect();
    let mut path = vec![entry];
    path.extend(system_path_entries());
    let spec = npm_script_spec(
        node.path(),
        cli.path(),
        "echo-argv",
        script_arguments.clone(),
        &package,
        child_environment(&path),
    )
    .unwrap();
    assert_eq!(&spec.arguments()[1..4], ["run", "echo-argv", "--"]);
    assert_eq!(&spec.arguments()[4..], script_arguments.as_slice());

    let ran = run(&spec).await;
    assert_eq!(ran.code, 0, "{:?}", ran.stderr);
    let line = ran
        .stdout
        .iter()
        .find(|line| line.starts_with('{'))
        .unwrap_or_else(|| panic!("no JSON line in {:?}", ran.stdout));
    let printed: serde_json::Value = serde_json::from_str(line).unwrap();
    // Observed contract: npm escapes each argument for its script shell, and
    // the script's Node receives every one unchanged, including the option-like
    // value after `--`.
    assert_eq!(printed["argv"], serde_json::json!(inputs));
    let cwd = PathBuf::from(printed["cwd"].as_str().unwrap());
    assert_eq!(
        std::fs::canonicalize(cwd).unwrap(),
        std::fs::canonicalize(&package).unwrap()
    );
}

#[test]
fn script_spec_omits_the_separator_without_arguments() {
    let node = resolve_node(&search(&[&node_path_entry()]), &HelperSettings::default())
        .expect(NODE_REQUIRED);
    let cli = resolve_npm_cli(
        &node,
        &HelperSearch::from_process_path(),
        &HelperSettings::default(),
    )
    .expect("npm ships with Node");
    let cwd = tempfile::tempdir().unwrap();
    let spec = npm_script_spec(
        node.path(),
        cli.path(),
        "validate:mods",
        vec![],
        cwd.path(),
        vec![],
    )
    .unwrap();
    assert_eq!(spec.arguments().len(), 3);
    assert_eq!(&spec.arguments()[1..], ["run", "validate:mods"]);
    #[cfg(windows)]
    assert!(
        !spec.arguments()[0].to_string_lossy().starts_with(r"\\?\"),
        "Node cannot run a verbatim npm-cli.js path"
    );
}

#[test]
fn injection_like_script_names_never_become_argv() {
    let node = resolve_node(&search(&[&node_path_entry()]), &HelperSettings::default())
        .expect(NODE_REQUIRED);
    let cli = resolve_npm_cli(
        &node,
        &HelperSearch::from_process_path(),
        &HelperSettings::default(),
    )
    .expect("npm ships with Node");
    let cwd = tempfile::tempdir().unwrap();
    for name in [
        "validate & calc",
        "--prefix=x",
        "a b",
        "",
        "a;b",
        "$(x)",
        "-",
        "a|b",
        "`x`",
    ] {
        let error = npm_script_spec(node.path(), cli.path(), name, vec![], cwd.path(), vec![])
            .expect_err(name);
        assert_eq!(error.helper(), Helper::NpmCli, "{name:?}");
        assert!(
            matches!(error.kind(), HelperErrorKind::Refused { .. }),
            "{name:?}: {error}"
        );
    }
}

#[tokio::test]
async fn node_through_a_linked_directory_resolves_to_the_canonical_file() {
    let entry = node_path_entry();
    let canonical = std::fs::canonicalize(entry.join(NODE)).unwrap();
    let temp = tempfile::tempdir().unwrap();
    let link = temp.path().join("node-link");
    let target = canonical.parent().unwrap();
    #[cfg(windows)]
    {
        // The test process lacks the symlink privilege; a junction needs none.
        use std::os::windows::process::CommandExt;
        let plain = |path: &Path| {
            let text = path.to_str().unwrap().to_owned();
            text.strip_prefix(r"\\?\")
                .map(str::to_owned)
                .unwrap_or(text)
        };
        let status = std::process::Command::new("cmd")
            .raw_arg(format!(
                "/D /C mklink /J \"{}\" \"{}\"",
                plain(&link),
                plain(target)
            ))
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success(), "mklink /J failed");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, &link).unwrap();

    let mut linked = vec![link.clone()];
    // The reference host's nvm-for-windows layout, when present.
    let nvm = PathBuf::from(r"C:\nvm4w\nodejs");
    if cfg!(windows) && nvm.join(NODE).is_file() {
        linked.push(nvm);
    } else {
        println!("note: no C:\\nvm4w\\nodejs link on this host; junction only");
    }
    for directory in linked {
        let node = resolve_node(&search(&[&directory]), &HelperSettings::default())
            .expect("node through the link");
        assert_eq!(node.path(), canonical, "{}", directory.display());
        let spec = node_spec(
            node.path(),
            vec!["-p".into(), "process.execPath".into()],
            temp.path(),
            child_environment(std::slice::from_ref(&directory)),
        )
        .unwrap();
        let ran = run(&spec).await;
        assert_eq!(ran.code, 0, "{:?}", ran.stderr);
        let exec_path = PathBuf::from(ran.stdout.first().expect("execPath line"));
        assert_eq!(std::fs::canonicalize(exec_path).unwrap(), canonical);
    }
}

#[tokio::test]
async fn filtered_environment_drops_secrets_and_unlisted_names_and_node_runs() {
    let entry = node_path_entry();
    let node = resolve_node(&search(&[&entry]), &HelperSettings::default()).expect(NODE_REQUIRED);
    let mut source: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    source.push(("VFA_PROBE_TOKEN".into(), "probe-secret-value".into()));
    source.push(("VFA_PROBE_UNLISTED".into(), "probe-plain-value".into()));
    source.push(("ProgramFiles(x86)".into(), "C:\\probe".into()));
    let environment = helper_environment(source);
    let names: Vec<&OsStr> = environment
        .iter()
        .map(|(name, _)| name.as_os_str())
        .collect();
    for dropped in ["VFA_PROBE_TOKEN", "VFA_PROBE_UNLISTED", "ProgramFiles(x86)"] {
        assert!(!names.contains(&OsStr::new(dropped)), "{dropped} kept");
    }
    assert!(names.iter().any(|name| name.eq_ignore_ascii_case("PATH")));

    let cwd = tempfile::tempdir().unwrap();
    let spec = node_spec(
        node.path(),
        vec![
            "-p".into(),
            "[process.env.VFA_PROBE_TOKEN, process.env.VFA_PROBE_UNLISTED].join('|')".into(),
        ],
        cwd.path(),
        environment,
    )
    .expect("ProgramSpec admits the filtered environment");
    let ran = run(&spec).await;
    assert_eq!(ran.code, 0, "{:?}", ran.stderr);
    assert_eq!(ran.stdout, ["|"]);
}

#[test]
fn missing_node_is_not_found_with_searched_locations_and_a_remedy() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let path = std::env::join_paths([first.path(), second.path()]).unwrap();
    let error = resolve_node(
        &HelperSearch::new(Some(path.clone())),
        &HelperSettings::default(),
    )
    .unwrap_err();
    assert_eq!(error.helper(), Helper::Node);
    assert!(matches!(error.kind(), HelperErrorKind::NotFound));
    let searched: Vec<&Path> = error.searched().iter().map(|c| c.path.as_path()).collect();
    assert_eq!(
        searched,
        [first.path().join(NODE), second.path().join(NODE)]
    );
    assert!(error
        .searched()
        .iter()
        .all(|candidate| matches!(candidate.rejection, CandidateRejection::Missing)));
    let text = error.to_string();
    for expected in [
        "Install Node.js yourself",
        "configure an explicit path to the node executable where the caller supports one",
        "Nothing is downloaded or installed",
    ] {
        assert!(text.contains(expected), "{text}");
    }
    for value in [
        path.to_string_lossy().into_owned(),
        first.path().to_string_lossy().into_owned(),
        second.path().to_string_lossy().into_owned(),
    ] {
        assert!(
            !text.contains(&value),
            "Display leaked an environment value: {text}"
        );
    }
    // No PATH at all is the same actionable miss, with nothing searched.
    let error = resolve_node(&HelperSearch::new(None), &HelperSettings::default()).unwrap_err();
    assert!(matches!(error.kind(), HelperErrorKind::NotFound));
    assert!(error.searched().is_empty());
}

#[test]
fn explicit_cmd_setting_is_refused_never_run_and_wins_over_path() {
    let temp = tempfile::tempdir().unwrap();
    let marker = temp.path().join("ran.txt");
    let shim = temp.path().join("node.cmd");
    std::fs::write(&shim, format!("@echo ran > \"{}\"\r\n", marker.display())).unwrap();
    let settings = HelperSettings {
        node: Some(shim.clone()),
        ..HelperSettings::default()
    };
    // A real node on PATH must not replace a failing explicit setting.
    let error = resolve_node(&search(&[&node_path_entry()]), &settings).unwrap_err();
    assert_eq!(error.helper(), Helper::Node);
    assert!(
        matches!(
            error.kind(),
            HelperErrorKind::Program(ProgramError::NotExecutable)
        ),
        "{error:?}"
    );
    // The setting is the one candidate searched; PATH was never scanned.
    assert_eq!(error.searched().len(), 1, "{error:?}");
    assert_eq!(error.searched()[0].path, shim);
    assert!(matches!(
        error.searched()[0].rejection,
        CandidateRejection::ExplicitSetting
    ));
    let text = error.to_string();
    assert!(
        text.contains("native launch admission") && text.contains("where the caller supports one"),
        "{text}"
    );
    assert!(!marker.exists(), "the shim was executed");
}

#[test]
fn relative_explicit_node_setting_is_refused() {
    let settings = HelperSettings {
        node: Some(PathBuf::from("bin").join(NODE)),
        ..HelperSettings::default()
    };
    let error = resolve_node(&HelperSearch::new(None), &settings).unwrap_err();
    assert!(matches!(
        error.kind(),
        HelperErrorKind::Program(ProgramError::RelativePath { .. })
    ));
}

#[test]
fn node_without_bundled_npm_reports_both_layouts() {
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("bin");
    fake_executable(&bin.join(NODE));
    let node = resolve_node(&search(&[&bin]), &HelperSettings::default()).unwrap();
    let error =
        resolve_npm_cli(&node, &HelperSearch::new(None), &HelperSettings::default()).unwrap_err();
    assert_eq!(error.helper(), Helper::NpmCli);
    assert!(matches!(error.kind(), HelperErrorKind::NotFound));
    let canonical_bin = std::fs::canonicalize(&bin).unwrap();
    let cli = Path::new("node_modules")
        .join("npm")
        .join("bin")
        .join("npm-cli.js");
    let searched: Vec<&Path> = error.searched().iter().map(|c| c.path.as_path()).collect();
    assert_eq!(
        searched,
        [
            canonical_bin.join(&cli),
            canonical_bin.parent().unwrap().join("lib").join(&cli),
        ]
    );
    let text = error.to_string();
    assert!(
        text.contains("npm-cli.js") && text.contains("Nothing is downloaded"),
        "{text}"
    );
}

#[test]
fn npm_layouts_are_tried_windows_first_then_unix_prefix() {
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("bin");
    fake_executable(&bin.join(NODE));
    let node = resolve_node(&search(&[&bin]), &HelperSettings::default()).unwrap();
    let cli = Path::new("node_modules")
        .join("npm")
        .join("bin")
        .join("npm-cli.js");
    let unix_layout = temp.path().join("lib").join(&cli);
    let windows_layout = bin.join(&cli);

    std::fs::create_dir_all(unix_layout.parent().unwrap()).unwrap();
    std::fs::write(&unix_layout, "").unwrap();
    let found =
        resolve_npm_cli(&node, &HelperSearch::new(None), &HelperSettings::default()).unwrap();
    assert_eq!(found.path(), std::fs::canonicalize(&unix_layout).unwrap());

    std::fs::create_dir_all(windows_layout.parent().unwrap()).unwrap();
    std::fs::write(&windows_layout, "").unwrap();
    let found =
        resolve_npm_cli(&node, &HelperSearch::new(None), &HelperSettings::default()).unwrap();
    assert_eq!(
        found.path(),
        std::fs::canonicalize(&windows_layout).unwrap()
    );
}

#[test]
fn npm_cli_must_be_a_regular_file() {
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("bin");
    fake_executable(&bin.join(NODE));
    let node = resolve_node(&search(&[&bin]), &HelperSettings::default()).unwrap();
    let windows_layout = bin
        .join("node_modules")
        .join("npm")
        .join("bin")
        .join("npm-cli.js");
    std::fs::create_dir_all(&windows_layout).unwrap();
    let error =
        resolve_npm_cli(&node, &HelperSearch::new(None), &HelperSettings::default()).unwrap_err();
    assert!(matches!(
        error.searched()[0].rejection,
        CandidateRejection::NotAFile
    ));

    let settings = HelperSettings {
        npm_cli: Some(windows_layout),
        ..HelperSettings::default()
    };
    let error = resolve_npm_cli(&node, &HelperSearch::new(None), &settings).unwrap_err();
    assert!(matches!(error.kind(), HelperErrorKind::Refused { .. }));
}

#[cfg(windows)]
#[test]
fn windows_apps_python3_stub_is_refused_unresolved() {
    let temp = tempfile::tempdir().unwrap();
    let apps = temp
        .path()
        .join("AppData")
        .join("Local")
        .join("Microsoft")
        .join("WindowsApps");
    fake_executable(&apps.join("python3.exe"));
    let error = resolve_python3(&search(&[&apps]), &HelperSettings::default()).unwrap_err();
    assert_eq!(error.helper(), Helper::Python3);
    assert!(
        matches!(error.kind(), HelperErrorKind::Refused { .. }),
        "{error:?}"
    );
    assert_eq!(error.searched().len(), 1);
    assert_eq!(error.searched()[0].path, apps.join("python3.exe"));
    assert!(matches!(
        error.searched()[0].rejection,
        CandidateRejection::AppExecutionAlias
    ));
    assert!(error.to_string().contains("App Execution Alias"), "{error}");

    // An explicit setting pointing at the stub is refused the same way.
    let settings = HelperSettings {
        python3: Some(apps.join("python3.exe")),
        ..HelperSettings::default()
    };
    let error = resolve_python3(&HelperSearch::new(None), &settings).unwrap_err();
    assert!(matches!(error.kind(), HelperErrorKind::Refused { .. }));
}

#[test]
fn python_alias_alone_is_not_accepted_as_python3() {
    #[cfg(windows)]
    const ALIAS: &str = "python.exe";
    #[cfg(not(windows))]
    const ALIAS: &str = "python";
    let temp = tempfile::tempdir().unwrap();
    fake_executable(&temp.path().join(ALIAS));
    let error = resolve_python3(&search(&[temp.path()]), &HelperSettings::default()).unwrap_err();
    assert!(
        matches!(error.kind(), HelperErrorKind::NotFound),
        "{error:?}"
    );
    let alias = error
        .searched()
        .iter()
        .find(|candidate| matches!(candidate.rejection, CandidateRejection::NotAccepted))
        .expect("the alias is listed as not accepted");
    assert_eq!(alias.path, temp.path().join(ALIAS));
    let text = error.to_string();
    assert!(
        text.contains(&format!("{ALIAS} was found but is not accepted")),
        "{text}"
    );
    assert!(text.contains("Install Python 3 yourself"), "{text}");
}

#[test]
fn relative_path_entries_are_skipped_and_listed() {
    let empty = tempfile::tempdir().unwrap();
    let relative = PathBuf::from("tests");
    let error = resolve_node(
        &search(&[&relative, empty.path()]),
        &HelperSettings::default(),
    )
    .unwrap_err();
    assert!(matches!(error.kind(), HelperErrorKind::NotFound));
    assert_eq!(error.searched()[0].path, relative.join(NODE));
    assert!(matches!(
        error.searched()[0].rejection,
        CandidateRejection::RelativeEntry
    ));
    assert!(matches!(
        error.searched()[1].rejection,
        CandidateRejection::Missing
    ));
}

/// `target` spelled relative to the current directory through `..` steps, when
/// both share a root (on Windows, the same drive).
fn relative_to_current_dir(target: &Path) -> Option<PathBuf> {
    use std::path::Component;
    let cwd = std::env::current_dir().ok()?;
    let prefix = |path: &Path| match path.components().next() {
        Some(Component::Prefix(prefix)) => Some(prefix.as_os_str().to_ascii_uppercase()),
        _ => None,
    };
    if prefix(&cwd) != prefix(target) {
        return None;
    }
    let mut relative = PathBuf::new();
    for component in cwd.components() {
        if matches!(component, Component::Normal(_)) {
            relative.push("..");
        }
    }
    for component in target.components() {
        if let Component::Normal(name) = component {
            relative.push(name);
        }
    }
    Some(relative)
}

#[test]
fn relative_entry_holding_a_program_is_still_skipped() {
    // A cwd-relative entry that does name a directory holding the program
    // must not be used.
    let temp = tempfile::tempdir().unwrap();
    fake_executable(&temp.path().join(NODE));
    let Some(entry) = relative_to_current_dir(temp.path()) else {
        println!("SKIP: the temp dir is on another drive, so it has no relative spelling");
        return;
    };
    assert!(entry.is_relative() && entry.join(NODE).is_file());
    let error = resolve_node(&search(&[&entry]), &HelperSettings::default())
        .expect_err("a relative PATH entry was used");
    assert!(matches!(
        error.searched()[0].rejection,
        CandidateRejection::RelativeEntry
    ));
}

#[tokio::test]
async fn real_python3_runs_when_installed() {
    let resolved = resolve_python3(
        &HelperSearch::from_process_path(),
        &HelperSettings::default(),
    );
    let python = match resolved {
        Ok(python) => python,
        Err(error) if cfg!(windows) => {
            println!(
                "SKIP real_python3_runs_when_installed: no real python3 on this host: {error}"
            );
            return;
        }
        Err(error) => panic!("installed python3 is required off Windows: {error}"),
    };
    let cwd = tempfile::tempdir().unwrap();
    let spec = ProgramSpec::resolve(
        python.path(),
        vec!["--version".into()],
        cwd.path(),
        helper_environment(std::env::vars_os()),
    )
    .unwrap();
    let ran = run(&spec).await;
    assert_eq!(ran.code, 0, "{:?}", ran.stderr);
    let line = ran
        .stdout
        .iter()
        .chain(&ran.stderr)
        .find(|line| line.starts_with("Python 3."))
        .cloned();
    assert!(line.is_some(), "{:?} {:?}", ran.stdout, ran.stderr);
    // The interpreter really ran: a status only it can choose comes back.
    let spec = ProgramSpec::resolve(
        python.path(),
        vec!["-c".into(), "import sys; sys.exit(7)".into()],
        cwd.path(),
        helper_environment(std::env::vars_os()),
    )
    .unwrap();
    assert_eq!(run(&spec).await.code, 7);
    println!(
        "RAN real_python3_runs_when_installed: {:?} {}",
        python.path(),
        line.unwrap()
    );
}

/// The npm CLI candidates for a fake node in `bin` with neither layout present.
fn layout_candidates(bin: &Path) -> Vec<PathBuf> {
    let canonical_bin = std::fs::canonicalize(bin).unwrap();
    let cli = Path::new("node_modules")
        .join("npm")
        .join("bin")
        .join("npm-cli.js");
    vec![
        canonical_bin.join(&cli),
        canonical_bin.parent().unwrap().join("lib").join(&cli),
    ]
}

#[test]
fn path_npm_that_is_not_npm_cli_is_listed_and_refused() {
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("bin");
    fake_executable(&bin.join(NODE));
    let node = resolve_node(&search(&[&bin]), &HelperSettings::default()).unwrap();
    // npm's own sh launcher, as installed beside node.exe on Windows, plus a
    // batch shim that must never be looked at.
    let launchers = temp.path().join("launchers");
    std::fs::create_dir(&launchers).unwrap();
    std::fs::write(
        launchers.join("npm"),
        "#!/usr/bin/env bash\nexec node \"$basedir/node_modules/npm/bin/npm-cli.js\" \"$@\"\n",
    )
    .unwrap();
    std::fs::write(launchers.join("npm.cmd"), "@echo ran\r\n").unwrap();
    let empty = tempfile::tempdir().unwrap();
    let relative = PathBuf::from("tests");
    let error = resolve_npm_cli(
        &node,
        &search(&[&relative, &launchers, empty.path()]),
        &HelperSettings::default(),
    )
    .unwrap_err();
    assert_eq!(error.helper(), Helper::NpmCli);
    assert!(
        matches!(error.kind(), HelperErrorKind::NotFound),
        "{error:?}"
    );
    let mut expected = layout_candidates(&bin);
    expected.extend([
        relative.join("npm"),
        launchers.join("npm"),
        empty.path().join("npm"),
    ]);
    let searched: Vec<&Path> = error.searched().iter().map(|c| c.path.as_path()).collect();
    assert_eq!(searched, expected);
    let rejections: Vec<&CandidateRejection> =
        error.searched().iter().map(|c| &c.rejection).collect();
    assert!(matches!(rejections[0], CandidateRejection::Missing));
    assert!(matches!(rejections[1], CandidateRejection::Missing));
    assert!(matches!(rejections[2], CandidateRejection::RelativeEntry));
    assert!(
        matches!(rejections[3], CandidateRejection::NotNpmCli),
        "{:?}",
        rejections[3]
    );
    assert!(matches!(rejections[4], CandidateRejection::Missing));
    assert!(error.to_string().contains("npm-cli.js"), "{error}");
}

/// On Windows, the real PATH `npm` beside `node.exe` is npm's sh launcher
/// script, which is not `npm-cli.js`.
#[cfg(windows)]
#[test]
fn real_windows_path_npm_launcher_is_refused() {
    let entry = node_path_entry();
    if !entry.join("npm").is_file() {
        println!(
            "SKIP real_windows_path_npm_launcher_is_refused: no extensionless npm beside node on this host; nothing was checked"
        );
        return;
    }
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("bin");
    fake_executable(&bin.join(NODE));
    let node = resolve_node(&search(&[&bin]), &HelperSettings::default()).unwrap();
    let error = resolve_npm_cli(&node, &search(&[&entry]), &HelperSettings::default())
        .expect_err("the sh launcher was accepted as npm-cli.js");
    let launcher = error
        .searched()
        .iter()
        .find(|candidate| candidate.path == entry.join("npm"))
        .expect("the PATH npm is listed");
    assert!(
        matches!(launcher.rejection, CandidateRejection::NotNpmCli),
        "{:?}",
        launcher.rejection
    );
}

/// Debian's apt layout: `/usr/bin/node` and `/usr/bin/npm` ->
/// `/usr/share/nodejs/npm/bin/npm-cli.js`, which neither layout finds.
#[cfg(unix)]
#[test]
fn path_npm_symlink_to_npm_cli_resolves_after_the_layouts() {
    let temp = tempfile::tempdir().unwrap();
    let bin = temp.path().join("usr").join("bin");
    fake_executable(&bin.join(NODE));
    let cli = temp
        .path()
        .join("usr")
        .join("share")
        .join("nodejs")
        .join("npm")
        .join("bin")
        .join("npm-cli.js");
    std::fs::create_dir_all(cli.parent().unwrap()).unwrap();
    std::fs::write(&cli, "").unwrap();
    std::os::unix::fs::symlink(&cli, bin.join("npm")).unwrap();
    let node = resolve_node(&search(&[&bin]), &HelperSettings::default()).unwrap();
    let found = resolve_npm_cli(&node, &search(&[&bin]), &HelperSettings::default()).unwrap();
    assert_eq!(found.helper(), Helper::NpmCli);
    assert_eq!(found.path(), std::fs::canonicalize(&cli).unwrap());

    // A link to anything not named npm-cli.js is refused.
    let other = temp.path().join("elsewhere").join("other.js");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::write(&other, "").unwrap();
    let decoy = temp.path().join("decoy");
    std::fs::create_dir(&decoy).unwrap();
    std::os::unix::fs::symlink(&other, decoy.join("npm")).unwrap();
    let error = resolve_npm_cli(&node, &search(&[&decoy]), &HelperSettings::default())
        .expect_err("a link to other.js was accepted");
    assert!(matches!(
        error.searched().last().unwrap().rejection,
        CandidateRejection::NotNpmCli
    ));

    // A layout beside node still wins over the PATH link.
    let layout = bin
        .join("node_modules")
        .join("npm")
        .join("bin")
        .join("npm-cli.js");
    std::fs::create_dir_all(layout.parent().unwrap()).unwrap();
    std::fs::write(&layout, "").unwrap();
    let found = resolve_npm_cli(&node, &search(&[&bin]), &HelperSettings::default()).unwrap();
    assert_eq!(found.path(), std::fs::canonicalize(&layout).unwrap());
}
