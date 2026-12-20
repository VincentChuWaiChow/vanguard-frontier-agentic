//! Identical portable ProgramSpec oracles for both consumer lock graphs.
//! Only the explicit finite fixture is executed; no async executor/tree claim.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tempfile::TempDir;
use vfa_engine::subprocess::program::{ProgramError, ProgramSpec};

pub struct Helper {
    _temp: TempDir,
    pub executable: PathBuf,
    pub cwd: PathBuf,
}

impl Helper {
    pub fn compile(manifest: &Path, artifacts: &Path, compiler: &OsStr) -> Self {
        assert!(manifest.is_absolute() && artifacts.is_absolute());
        assert!(
            manifest.join("tests/support/process_helper.rs").is_file(),
            "selected helper source is missing"
        );
        std::fs::create_dir_all(artifacts).unwrap();
        let temp = tempfile::tempdir_in(artifacts).unwrap();
        let root = temp.path().canonicalize().unwrap();
        let directory = root.join("helper Ω 空 spaces");
        std::fs::create_dir(&directory).unwrap();
        let executable =
            directory.join(format!("controlled-helper{}", std::env::consts::EXE_SUFFIX));
        let output = Command::new(compiler)
            .current_dir(manifest)
            .args(["--edition=2021", "--crate-name=vfa_process_contract_helper"])
            .arg(manifest.join("tests/support/process_helper.rs"))
            .arg("-o")
            .arg(&executable)
            .output()
            .expect("an installed compiler is required; never skip or install a helper compiler");
        assert!(
            output.status.success(),
            "helper compilation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let cwd = root.join("selected cwd Ω 空 ; literal");
        std::fs::create_dir(&cwd).unwrap();
        Self {
            _temp: temp,
            executable,
            cwd,
        }
    }

    pub fn spec(
        &self,
        arguments: Vec<OsString>,
        environment: Vec<(OsString, OsString)>,
    ) -> ProgramSpec {
        // Explicit Windows loader context only; never ambient inheritance in
        // ProgramSpec. Other caller-selected keys remain absent.
        #[cfg(windows)]
        let environment = {
            let mut environment = environment;
            if let Some(root) = std::env::var_os("SystemRoot") {
                environment.push((OsString::from("SystemRoot"), root));
            }
            environment
        };
        ProgramSpec::resolve(&self.executable, arguments, &self.cwd, environment).unwrap()
    }
}

pub fn invalid_paths_arguments_and_environment_fail_without_execution() {
    let fixture = tempfile::tempdir().unwrap();
    let cwd = fixture.path().canonicalize().unwrap();
    let executable = std::env::current_exe().unwrap().canonicalize().unwrap();
    let resolve = |exe: &Path, args, dir: &Path, environment| {
        ProgramSpec::resolve(exe, args, dir, environment)
    };
    assert!(matches!(
        resolve(Path::new("relative"), Vec::new(), &cwd, Vec::new()),
        Err(ProgramError::RelativePath { .. })
    ));
    assert!(resolve(
        &cwd.join("missing-executable"),
        Vec::new(),
        &cwd,
        Vec::new()
    )
    .is_err());
    assert!(matches!(
        resolve(&cwd, Vec::new(), &cwd, Vec::new()),
        Err(ProgramError::NotExecutable)
    ));
    assert!(matches!(
        resolve(&executable, Vec::new(), &executable, Vec::new()),
        Err(ProgramError::NotDirectory)
    ));
    assert!(resolve(
        &executable,
        Vec::new(),
        &cwd.join("missing-directory"),
        Vec::new()
    )
    .is_err());
    assert!(matches!(
        resolve(
            &executable,
            vec![OsString::from("bad\0argument")],
            &cwd,
            Vec::new()
        ),
        Err(ProgramError::Nul { field: "argument" })
    ));
    let nul_path = cwd.join("bad\0path");
    assert!(matches!(
        resolve(&nul_path, Vec::new(), &cwd, Vec::new()),
        Err(ProgramError::Nul {
            field: "executable"
        })
    ));
    assert!(matches!(
        resolve(&executable, Vec::new(), &nul_path, Vec::new()),
        Err(ProgramError::Nul {
            field: "working directory"
        })
    ));
    for name in ["", "bad=name", "bad name", "1START", "Ω"] {
        assert!(matches!(
            resolve(
                &executable,
                Vec::new(),
                &cwd,
                vec![(name.into(), "value".into())]
            ),
            Err(ProgramError::InvalidEnvironmentName)
        ));
    }
    for name in [
        "AWS_SECRET_ACCESS_KEY",
        "github_token",
        "SSH_AUTH_SOCK",
        "NODE_OPTIONS",
        "NPM_CONFIG_USERCONFIG",
    ] {
        assert!(matches!(
            resolve(
                &executable,
                Vec::new(),
                &cwd,
                vec![(name.into(), "must-not-be-inherited".into())]
            ),
            Err(ProgramError::DeniedEnvironmentKey(_))
        ));
    }
    assert!(matches!(
        resolve(
            &executable,
            Vec::new(),
            &cwd,
            vec![("VISIBLE".into(), "bad\0value".into())]
        ),
        Err(ProgramError::Nul {
            field: "environment value"
        })
    ));
    assert!(matches!(
        resolve(
            &executable,
            Vec::new(),
            &cwd,
            vec![
                ("VISIBLE".into(), "one".into()),
                ("VISIBLE".into(), "two".into())
            ]
        ),
        Err(ProgramError::DuplicateEnvironmentKey(_))
    ));
    assert_eq!(
        std::fs::read_dir(cwd).unwrap().count(),
        0,
        "validation must not execute or create artifacts"
    );
}

pub fn debug_hides_selected_environment_values_and_arguments() {
    let fixture = tempfile::tempdir().unwrap();
    let executable = std::env::current_exe().unwrap();
    let spec = ProgramSpec::resolve(
        &executable,
        vec!["argument-sentinel-never-log".into()],
        fixture.path(),
        vec![("VISIBLE".into(), "environment-sentinel-never-log".into())],
    )
    .unwrap();
    let diagnostic = format!("{spec:?}");
    assert!(diagnostic.contains("VISIBLE"));
    assert!(!diagnostic.contains("environment-sentinel-never-log"));
    assert!(!diagnostic.contains("argument-sentinel-never-log"));
}

/// APFS and HFS+ refuse file names that are not valid UTF-8 with EILSEQ, so on
/// macOS a non-Unicode path cannot exist and the resolve/JSON contract for it is
/// unreachable there. The refusal itself is asserted rather than skipped; any
/// other error, or a refusal on another platform, fails the test.
#[cfg(unix)]
fn created_non_unicode_fixture(result: std::io::Result<()>) -> bool {
    match result {
        Ok(()) => true,
        // 92 is EILSEQ on Darwin (sys/errno.h).
        #[cfg(target_os = "macos")]
        Err(error) if error.raw_os_error() == Some(92) => false,
        Err(error) => panic!("cannot create the non-Unicode fixture: {error}"),
    }
}

#[cfg(unix)]
pub fn native_non_unicode_paths_and_arguments_are_preserved_but_json_fails() {
    use std::os::unix::ffi::OsStringExt;
    use std::os::unix::fs::PermissionsExt;
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().canonicalize().unwrap();
    let executable = root.join(OsString::from_vec(b"native-executable-\xff".to_vec()));
    if created_non_unicode_fixture(std::fs::write(
        &executable,
        b"native identity fixture; never executed\n",
    )) {
        std::fs::set_permissions(&executable, std::fs::Permissions::from_mode(0o700)).unwrap();
        let spec = ProgramSpec::resolve(&executable, Vec::new(), &root, Vec::new()).unwrap();
        assert_eq!(spec.executable().as_os_str(), executable.as_os_str());
        assert!(matches!(
            spec.to_json(),
            Err(ProgramError::Unrepresentable {
                field: "executable"
            })
        ));
        let mut permissions = std::fs::metadata(&executable).unwrap().permissions();
        permissions.set_mode(0o600);
        std::fs::set_permissions(&executable, permissions).unwrap();
        assert!(matches!(
            ProgramSpec::resolve(&executable, Vec::new(), &root, Vec::new()),
            Err(ProgramError::NotExecutable)
        ));
    }
    // Arguments never touch the filesystem, so this holds on every unix.
    let invalid = OsString::from_vec(b"native-argument-\xff".to_vec());
    let spec = ProgramSpec::resolve(
        &std::env::current_exe().unwrap(),
        vec![invalid.clone()],
        &root,
        Vec::new(),
    )
    .unwrap();
    assert_eq!(spec.arguments(), [invalid]);
    assert!(matches!(
        spec.to_json(),
        Err(ProgramError::Unrepresentable { field: "argument" })
    ));
    let directory = root.join(OsString::from_vec(b"native-directory-\xfe".to_vec()));
    if created_non_unicode_fixture(std::fs::create_dir(&directory)) {
        let spec = ProgramSpec::resolve(
            &std::env::current_exe().unwrap(),
            Vec::new(),
            &directory,
            Vec::new(),
        )
        .unwrap();
        assert_eq!(spec.working_directory(), directory);
        assert!(matches!(
            spec.to_json(),
            Err(ProgramError::Unrepresentable {
                field: "working directory"
            })
        ));
    }
}

/// Windows counterpart: an unpaired UTF-16 surrogate is a valid native
/// argument and NTFS name but has no UTF-8 form. The identity is kept and only
/// JSON refuses it.
#[cfg(windows)]
pub fn native_non_unicode_paths_and_arguments_are_preserved_but_json_fails() {
    use std::os::windows::ffi::OsStringExt;
    let unpaired = |prefix: &str| {
        let mut wide: Vec<u16> = prefix.encode_utf16().collect();
        wide.push(0xD800);
        OsString::from_wide(&wide)
    };
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture.path().canonicalize().unwrap();
    let invalid = unpaired("native-argument-");
    assert!(invalid.to_str().is_none());
    let spec = ProgramSpec::resolve(
        &std::env::current_exe().unwrap(),
        vec![invalid.clone()],
        &root,
        Vec::new(),
    )
    .unwrap();
    assert_eq!(spec.arguments(), [invalid]);
    assert!(matches!(
        spec.to_json(),
        Err(ProgramError::Unrepresentable { field: "argument" })
    ));
    let directory = root.join(unpaired("native-directory-"));
    std::fs::create_dir(&directory).unwrap();
    let spec = ProgramSpec::resolve(
        &std::env::current_exe().unwrap(),
        Vec::new(),
        &directory,
        Vec::new(),
    )
    .unwrap();
    assert_eq!(spec.working_directory(), directory);
    assert!(matches!(
        spec.to_json(),
        Err(ProgramError::Unrepresentable {
            field: "working directory"
        })
    ));
}

#[cfg(windows)]
pub fn windows_batch_files_are_not_admitted_as_shell_free_executables() {
    let fixture = tempfile::tempdir().unwrap();
    let executable = fixture.path().join("never-invoke.cmd");
    std::fs::write(&executable, "@echo must-not-run\r\n").unwrap();
    assert!(matches!(
        ProgramSpec::resolve(&executable, Vec::new(), fixture.path(), Vec::new()),
        Err(ProgramError::NotExecutable)
    ));
}

fn finite_output(spec: &ProgramSpec) -> Output {
    let mut child = spec
        .command()
        .unwrap()
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // These three fixture modes emit less than a pipe buffer. This is not a
    // streaming/drain test. Overproducing or stalled fixtures fail the deadline.
    let started = Instant::now();
    let observed = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Err(error) => break Err(error),
            Ok(None) if started.elapsed() >= Duration::from_secs(10) => {
                break Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "finite helper deadline",
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(1)),
        }
    };
    if observed.is_err() {
        let _ = child.kill();
    }
    // Always attempt wait before asserting a failed observation. Drop/kill alone
    // is not direct-child reaping; this makes no descendant ownership claim.
    let waited = child.wait().expect("finite helper must be reaped");
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    child
        .stdout
        .take()
        .unwrap()
        .take(4097)
        .read_to_end(&mut stdout)
        .unwrap();
    child
        .stderr
        .take()
        .unwrap()
        .take(4097)
        .read_to_end(&mut stderr)
        .unwrap();
    assert_eq!(
        observed.expect("finite helper must exit before deadline"),
        waited
    );
    assert!(
        stdout.len() <= 4096 && stderr.len() <= 4096,
        "finite fixture capture exceeded its bound"
    );
    Output {
        status: waited,
        stdout,
        stderr,
    }
}

pub fn finite_launch_contracts(helper: &Helper) {
    let values = [
        "space argument",
        "Ω 空",
        "; touch injected-marker",
        "$(touch injected-marker)",
        "& echo injected>injected-marker",
        "C:\\native\\path with spaces",
        "a\"quoted\\value",
    ];
    let marker = helper.cwd.join("injected-marker");
    let arguments = std::iter::once(OsString::from("snapshot"))
        .chain(values.iter().map(OsString::from))
        .collect();
    let spec = helper.spec(
        arguments,
        vec![("VFA_VISIBLE".into(), "selected-value".into())],
    );
    let output = finite_output(&spec);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let actual: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(actual["arguments"], json!(values));
    assert_eq!(
        PathBuf::from(actual["cwd"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        helper.cwd
    );
    assert_eq!(actual["environment"]["VFA_VISIBLE"], "selected-value");
    // Without an ambient PATH the null check below would pass vacuously.
    assert!(
        std::env::var_os("PATH").is_some(),
        "shared launch oracle needs a genuine ambient PATH to reject"
    );
    assert!(actual["environment"]["PATH"].is_null());
    assert!(actual["environment"]["AWS_SECRET_ACCESS_KEY"].is_null());
    assert!(
        !marker.exists(),
        "native argv must never be interpreted by a shell"
    );
    let serialized = spec.to_json().unwrap();
    assert_eq!(
        serialized["arguments"],
        json!(["snapshot"].into_iter().chain(values).collect::<Vec<_>>())
    );
    assert_eq!(serialized["environment"]["VFA_VISIBLE"], "selected-value");

    let output = finite_output(&helper.spec(vec!["exit".into(), "37".into()], Vec::new()));
    assert_eq!(output.status.code(), Some(37));
    assert!(output.stdout.is_empty() && output.stderr.is_empty());
    let output = finite_output(&helper.spec(vec!["streams".into()], Vec::new()));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"stdout-one\nstdout-two\n");
    assert_eq!(output.stderr, b"stderr-one\nstderr-two\n");
}
