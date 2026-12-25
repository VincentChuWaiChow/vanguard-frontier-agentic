//! Execution manifests and session trust (task 4.5, design D2, D5 and D10).
//! The numbered checks are in `.kiro/specs/gpui-desktop/evals/task-4.5.md`.
#![cfg(any(unix, windows))]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use vfa_engine::engine::execution_manifest::{
    DeclaredEffect, ExecutionManifest, FileRole, HelperOperation, InventoryChange, ManifestError,
    Uncertainty, EXPORTER,
};
use vfa_engine::engine::helper_runtime::{Helper, HelperSearch, HelperSettings};
use vfa_engine::engine::session::{RefreshTrigger, SourceSession};
use vfa_engine::engine::trust::{
    AuthorizedLaunch, TrustLedger, TrustPrompt, TrustReason, TrustRefusal, TrustScope,
    HELPER_PRIVILEGES,
};

const PACKAGE: &str = r#"{
  "name": "@raishin/vanguard-frontier-agentic",
  "scripts": {
    "prevalidate": "node scripts/before.mjs",
    "validate": "npm run validate:one && npm run validate:two && npm run validate:tests",
    "postvalidate": "node scripts/after.mjs",
    "validate:one": "python3 tests/one.py --check && npm run validate",
    "validate:two": "node --test tests/two.test.mjs tests/three.test.mjs",
    "validate:tests": "python3 -m unittest discover -s suites/unit -p \"test_*.py\"",
    "one:file": "python3 tests/one.py",
    "one:suite": "python3 -m unittest discover -s suites/unit",
    "odd:shell": "node scripts/before.mjs | tee log",
    "odd:command": "npx something",
    "odd:prefix": "npm run validate:two --prefix sub",
    "odd:arguments": "npm run validate:two -- other.mjs",
    "odd:directory": "node --test tests",
    "odd:pattern": "node --test \"tests/*.mjs\"",
    "odd:suite": "python3 -m unittest discover -s nowhere",
    "odd:missing": "node scripts/absent.mjs",
    "odd:python": "python3 tests/one.py | tee log",
    "odd:environment": "MODE=1 node scripts/before.mjs",
    "odd:options": "python3 -m unittest discover -s suites/unit -t tools",
    "odd:chain": "npm run validate:two & npm run one:file & npm run absent & wait",
    "odd:absent": "npm run absent",
    "odd:flag": "node --no-warnings scripts/before.mjs",
    "odd:quoted": "sh -c \"node scripts/before.mjs\"",
    "odd:either": "npm run one:file || npm run validate:two",
    "odd:elsewhere": "cd tools && node there.mjs && npm run --silent one:file",
    "odd:linked": "npm run with:link || true",
    "with:link": "node --test scripts/linked.mjs scripts/after.mjs",
    "with:setting": "node scripts/before.mjs --config=tools/plugin.mjs",
    "with:space": "node scripts/before.mjs \"tools/my plugin.mjs\"",
    "with:words": "node scripts/before.mjs apply --check --dry-run",
    "with:file": "node scripts/before.mjs plugin.mjs",
    "with:list": "node scripts/before.mjs --plugins=a,b",
    "with:short": "node scripts/before.mjs -cplugin.mjs",
    "with:directory": "python3 tests/one.py tools",
    "with:pattern": "node scripts/before.mjs \"tools/*.mjs\""
  }
}"#;

const MODULE: &str = "import path from \"node:path\";\nexport const root = path.resolve(\".\");\n";

/// A checkout, and a directory of stand-in runtimes.
struct Fixture {
    temp: tempfile::TempDir,
    root: PathBuf,
    bin: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source Ω 東京 spaces");
        let bin = temp.path().join("bin");
        let fixture = Self { temp, root, bin };
        for (path, text) in [
            ("package.json", PACKAGE),
            ("package-lock.json", "{}"),
            (
                EXPORTER,
                "import fs from \"node:fs\";\nimport {\n  root,\n} from \"./lib/a.mjs\";\n",
            ),
            ("scripts/lib/a.mjs", MODULE),
            ("scripts/before.mjs", ""),
            ("scripts/after.mjs", ""),
            ("tests/one.py", "import helper\n"),
            ("tests/helper.py", ""),
            ("tests/two.test.mjs", "import \"../scripts/lib/a.mjs\";\n"),
            ("tests/three.test.mjs", "import test from \"node:test\";\n"),
            ("suites/unit/test_a.py", ""),
            ("catalog/agents.json", "[]"),
            (
                "agents/aws/alpha/metadata.json",
                r#"{"harness_variants":{"codex":"agents/aws/alpha/codex.toml"}}"#,
            ),
            ("agents/aws/alpha/codex.toml", "name = \"alpha\"\n"),
            ("skills/aws/alpha/SKILL.md", "# Alpha\n"),
        ] {
            fixture.write(path, text);
        }
        let suffix = std::env::consts::EXE_SUFFIX;
        for program in [format!("node{suffix}"), format!("python3{suffix}")] {
            fixture.runtime(&program);
        }
        let npm = fixture.bin.join("node_modules/npm/bin/npm-cli.js");
        std::fs::create_dir_all(npm.parent().unwrap()).unwrap();
        std::fs::write(npm, "// npm\n").unwrap();
        fixture
    }

    fn write(&self, path: &str, text: &str) {
        let file = self.root.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }

    /// A stand-in program. It is no script and as large as the smallest Node
    /// that is taken for a whole one, so nothing takes it for a launcher.
    fn runtime(&self, name: &str) {
        self.program(name, "not a real program");
        let file = std::fs::File::options()
            .write(true)
            .open(self.bin.join(name));
        file.unwrap().set_len(16 * 1024 * 1024).unwrap();
    }

    fn program(&self, name: &str, text: &str) {
        program(&self.bin.join(name), text);
    }

    fn search(&self) -> HelperSearch {
        HelperSearch::new(Some(self.bin.clone().into_os_string()))
    }

    fn session(&self) -> SourceSession {
        let mut session = SourceSession::new();
        session.select(&self.root).unwrap();
        session
    }

    fn observe(&self, operation: &HelperOperation) -> Result<ExecutionManifest, ManifestError> {
        let session = self.session();
        ExecutionManifest::observe(
            session.snapshot().unwrap().context(),
            operation,
            &self.search(),
            &HelperSettings::default(),
        )
    }

    /// Every path below the fixture with its content.
    fn everything(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        let mut pending = vec![self.temp.path().to_path_buf()];
        while let Some(directory) = pending.pop() {
            for entry in std::fs::read_dir(&directory).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    pending.push(path.clone());
                    found.insert(path, Vec::new());
                } else {
                    let bytes = std::fs::read(&path).unwrap();
                    found.insert(path, bytes);
                }
            }
        }
        found
    }
}

fn program(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// One session with its ledger, over a fixture.
struct Trusting<'a> {
    fixture: &'a Fixture,
    session: SourceSession,
    ledger: TrustLedger,
}

impl<'a> Trusting<'a> {
    fn new(fixture: &'a Fixture) -> Self {
        Self {
            fixture,
            session: fixture.session(),
            ledger: TrustLedger::new(),
        }
    }

    fn review(&mut self, operation: &HelperOperation) -> Result<(), TrustRefusal> {
        self.ledger.review(
            &self.session,
            operation,
            &self.fixture.search(),
            &HelperSettings::default(),
        )
    }

    fn prompt(&mut self, operation: &HelperOperation) -> TrustPrompt {
        prompt(self.review(operation))
    }

    fn trust(&mut self, operation: &HelperOperation) {
        let prompt = self.prompt(operation);
        self.ledger.approve(&self.session, prompt).unwrap();
    }

    fn launch(&mut self, operation: &HelperOperation) -> Result<AuthorizedLaunch, TrustRefusal> {
        self.launch_with(operation, &[])
    }

    fn launch_with(
        &mut self,
        operation: &HelperOperation,
        arguments: &[&str],
    ) -> Result<AuthorizedLaunch, TrustRefusal> {
        self.ledger.authorize(
            &self.session,
            operation,
            arguments.iter().map(OsString::from).collect(),
            &self.fixture.search(),
            &HelperSettings::default(),
            [
                ("HOME", "/home/x"),
                ("PATH", "/elsewhere"),
                ("NODE_OPTIONS", "--require=x"),
                ("NODE_PATH", "/elsewhere"),
                ("PathExt", ".PY"),
            ]
            .map(|(name, value)| (name.into(), value.into())),
        )
    }
}

fn prompt<T: std::fmt::Debug>(refused: Result<T, TrustRefusal>) -> TrustPrompt {
    match refused {
        Err(TrustRefusal::TrustRequired(prompt)) => *prompt,
        other => panic!("expected a trust question, got {other:?}"),
    }
}

fn script(name: &str) -> HelperOperation {
    HelperOperation::PackageScript(name.into())
}

fn paths(manifest: &ExecutionManifest, role: FileRole) -> Vec<&str> {
    manifest
        .files()
        .iter()
        .filter(|file| file.role == role)
        .map(|file| file.path.as_str())
        .collect()
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

// Check 1. On Unix the stand-ins leave a marker if anything starts them.
#[test]
fn browsing_and_trusting_run_nothing_and_write_nothing() {
    let fixture = Fixture::new();
    #[cfg(unix)]
    let marker = fixture.temp.path().join("a-runtime-ran");
    #[cfg(unix)]
    for name in ["node", "python3", "node_modules/npm/bin/npm-cli.js"] {
        fixture.program(name, &format!("#!/bin/sh\ntouch '{}'\n", marker.display()));
        let started = std::process::Command::new(fixture.bin.join(name)).status();
        assert!(started.unwrap().success());
        std::fs::remove_file(&marker).expect("starting a stand-in leaves the marker");
    }
    let before = fixture.everything();
    let mut trusting = Trusting::new(&fixture);
    trusting.session.refresh(RefreshTrigger::Manual).unwrap();
    for operation in [
        HelperOperation::ExportPreview,
        script("validate"),
        script("odd:shell"),
    ] {
        trusting.trust(&operation);
        let _ = trusting.launch(&operation).unwrap();
    }
    assert_eq!(fixture.everything(), before);
}

// Check 2.
#[test]
fn an_export_lists_its_code_and_data_with_their_hashes() {
    let fixture = Fixture::new();
    let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
    assert!(manifest.is_complete(), "{:?}", manifest.uncertainties());
    assert_eq!(
        paths(&manifest, FileRole::Configuration),
        ["package-lock.json", "package.json"]
    );
    assert_eq!(paths(&manifest, FileRole::Script), [EXPORTER]);
    assert_eq!(paths(&manifest, FileRole::Module), ["scripts/lib/a.mjs"]);
    assert_eq!(
        paths(&manifest, FileRole::Data),
        [
            "agents/aws/alpha/codex.toml",
            "agents/aws/alpha/metadata.json",
            "catalog/agents.json",
            "skills/aws/alpha/SKILL.md",
        ]
    );
    assert_eq!(manifest.files().len(), 8);
    for file in manifest.files() {
        let bytes = std::fs::read(fixture.root.join(&file.path)).unwrap();
        assert_eq!(
            (&file.sha256, file.bytes),
            (&sha256(&bytes), bytes.len() as u64)
        );
    }
    let [node] = manifest.runtimes() else {
        panic!("{:?}", manifest.runtimes());
    };
    assert_eq!(node.helper, Helper::Node);
    assert_eq!(node.sha256, sha256(&std::fs::read(&node.path).unwrap()));
}

// Check 2. If this fails, the exporter now loads something the inventory
// cannot follow, and Desktop would ask for trust before every single export.
#[test]
fn the_real_exporter_has_a_complete_inventory() {
    let fixture = Fixture::new();
    for path in [
        EXPORTER,
        "scripts/lib/harness-profiles.mjs",
        "catalog/harness-profiles.json",
    ] {
        fixture.write(
            path,
            &std::fs::read_to_string(repository().join(path)).unwrap(),
        );
    }
    let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
    assert_eq!(manifest.uncertainties(), []);
    assert_eq!(
        paths(&manifest, FileRole::Module),
        ["scripts/lib/harness-profiles.mjs"]
    );
}

#[test]
fn a_harness_file_outside_the_data_directories_is_listed() {
    let fixture = Fixture::new();
    fixture.write("extra/codex.toml", "x");
    fixture.write(
        "agents/aws/beta/metadata.json",
        r#"{"harness_variants":{"codex":"extra/codex.toml","cursor":"../outside","kiro":"gone.md"}}"#,
    );
    let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
    assert!(paths(&manifest, FileRole::Data).contains(&"extra/codex.toml"));
    assert_eq!(
        manifest.uncertainties(),
        ["../outside", "gone.md"].map(|path| Uncertainty::Missing { path: path.into() })
    );
}

// Such a file cannot be there, so it is missing like any other. A directory
// that cannot be looked at for this reason is named and never left out: a whole
// path can be too long as well, and then something is there.
#[test]
fn a_name_that_the_system_does_not_allow_is_listed_as_missing() {
    // Unix allows nearly every character, but not this many.
    let odd = if cfg!(windows) {
        "a<b".to_owned()
    } else {
        "x".repeat(300)
    };
    let fixture = Fixture::new();
    fixture.write("scripts/lib/a.mjs", &format!("import \"./{odd}.mjs\";\n"));
    fixture.write(
        "agents/aws/beta/metadata.json",
        &format!(r#"{{"harness_variants":{{"codex":"{odd}/codex.toml"}}}}"#),
    );
    let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
    let mut missing = [
        format!("{odd}/codex.toml"),
        format!("scripts/lib/{odd}.mjs"),
    ];
    missing.sort();
    assert_eq!(
        manifest.uncertainties(),
        missing.map(|path| Uncertainty::Missing { path })
    );
    for program in ["node", "python3"] {
        let command = format!(r#"{program} \"{odd}/a\""#);
        fixture.write("package.json", &PACKAGE.replace("npx something", &command));
        let manifest = fixture.observe(&script("odd:command")).unwrap();
        let path = format!("{odd}/a");
        for expected in [
            Uncertainty::Missing { path },
            Uncertainty::NotListed { path: odd.clone() },
        ] {
            assert!(
                manifest.uncertainties().contains(&expected),
                "{program}: {:?}",
                manifest.uncertainties()
            );
        }
    }
}

// Node takes a `.js` file for a module or not, as the nearest package.json says,
// and a file without an ending too.
#[test]
fn the_package_file_that_decides_how_a_module_is_read_is_listed() {
    let preview = HelperOperation::ExportPreview;
    let fixture = Fixture::new();
    let nearest = "scripts/package.json";
    fixture.write(nearest, r#"{"type":"module"}"#);
    // The name of a `.mjs` file says it already.
    let manifest = fixture.observe(&preview).unwrap();
    assert_eq!(
        paths(&manifest, FileRole::Configuration),
        ["package-lock.json", "package.json"]
    );

    fixture.write("scripts/lib/a.mjs", "import \"./deep/b.js\";\n");
    fixture.write("scripts/lib/deep/b.js", "");
    let mut trusting = Trusting::new(&fixture);
    let question = trusting.prompt(&preview);
    assert!(question.manifest().is_complete());
    assert_eq!(
        paths(question.manifest(), FileRole::Configuration),
        ["package-lock.json", "package.json", nearest]
    );
    trusting
        .ledger
        .approve(&trusting.session, question)
        .unwrap();
    fixture.write(nearest, r#"{"type":"commonjs"}"#);
    assert_eq!(
        prompt(trusting.launch(&preview)).reason(),
        &TrustReason::Changed(vec![InventoryChange::Changed(nearest.into())])
    );

    // A nearer one takes its place, whatever it says.
    trusting.trust(&preview);
    let nearer = "scripts/lib/package.json";
    fixture.write(nearer, "{}");
    assert_eq!(
        prompt(trusting.launch(&preview)).reason(),
        &TrustReason::Changed(vec![
            InventoryChange::Added(nearer.into()),
            InventoryChange::Removed(nearest.into()),
        ])
    );

    // What is not a readable file is named, and the next one is listed too.
    fixture.write("tools/bin/run", "");
    fixture.write("tools/package.json", "{}");
    fixture.write("tools/bin/package.json/a", "");
    fixture.write(
        "package.json",
        &PACKAGE.replace("npx something", "node tools/bin/run"),
    );
    let manifest = fixture.observe(&script("odd:command")).unwrap();
    assert!(paths(&manifest, FileRole::Configuration).contains(&"tools/package.json"));
    assert!(manifest.uncertainties().contains(&Uncertainty::NotListed {
        path: "tools/bin/package.json".into()
    }));
}

// Check 3.
#[test]
fn a_package_script_lists_its_whole_chain() {
    let fixture = Fixture::new();
    fixture.write(".npmrc", "fund=false\n");
    let manifest = fixture.observe(&script("validate")).unwrap();
    assert_eq!(
        paths(&manifest, FileRole::Configuration),
        [".npmrc", "package-lock.json", "package.json"]
    );
    assert_eq!(
        paths(&manifest, FileRole::Script),
        [
            "scripts/after.mjs",
            "scripts/before.mjs",
            "tests/one.py",
            "tests/three.test.mjs",
            "tests/two.test.mjs",
        ]
    );
    assert_eq!(paths(&manifest, FileRole::Module), ["scripts/lib/a.mjs"]);
    assert_eq!(
        paths(&manifest, FileRole::Neighbour),
        [EXPORTER, "suites/unit/test_a.py", "tests/helper.py"]
    );
    assert_eq!(
        manifest
            .runtimes()
            .iter()
            .map(|file| file.helper)
            .collect::<Vec<_>>(),
        [Helper::Node, Helper::NpmCli, Helper::Python3]
    );
    assert_eq!(
        manifest.uncertainties(),
        [
            Uncertainty::NpmConfiguration,
            Uncertainty::PythonModules,
            Uncertainty::Loads {
                path: "tests/three.test.mjs".into(),
                what: "the Node module test".into()
            },
        ]
    );
}

// Node tries three endings on the name of a script before it takes the name for
// a directory. Its test runner does not, and Python does not.
#[test]
fn a_script_named_without_its_ending_is_followed() {
    let fixture = Fixture::new();
    fixture.write("tools/a.js", "import \"../scripts/lib/a.mjs\";\n");
    fixture.write("tools/a.json", "{}");
    fixture.write("tools/b.mjs", "");
    let observe = |command: &str| {
        fixture.write("package.json", &PACKAGE.replace("npx something", command));
        fixture.observe(&script("odd:command")).unwrap()
    };
    // One that is not there could be written by an earlier command, so what is
    // beside it is listed.
    for (command, path) in [
        ("node tools/b", "tools/b"),
        ("node --test tools/a", "tools/a"),
        ("python3 tools/a", "tools/a"),
    ] {
        let manifest = observe(command);
        let missing = Uncertainty::Missing { path: path.into() };
        assert!(manifest.uncertainties().contains(&missing), "{command}");
        assert_eq!(
            paths(&manifest, FileRole::Neighbour),
            ["tools/a.js", "tools/a.json", "tools/b.mjs"],
            "{command}"
        );
    }
    let followed = |script: &str| {
        let manifest = observe("node tools/a");
        assert_eq!(paths(&manifest, FileRole::Script), [script]);
        assert!(!manifest
            .uncertainties()
            .iter()
            .any(|found| matches!(found, Uncertainty::Command { .. })));
        manifest
    };
    let manifest = followed("tools/a.js");
    assert_eq!(paths(&manifest, FileRole::Module), ["scripts/lib/a.mjs"]);
    fixture.write("tools/a/index.js", "");
    followed("tools/a.js");
    std::fs::remove_dir_all(fixture.root.join("tools/a")).unwrap();
    fixture.write("tools/a", "");
    followed("tools/a");
}

#[test]
fn python_is_listed_for_a_file_and_for_a_suite() {
    let fixture = Fixture::new();
    for name in ["one:file", "one:suite"] {
        let manifest = fixture.observe(&script(name)).unwrap();
        assert!(manifest.runtime(Helper::Python3).is_some(), "{name}");
        assert!(manifest
            .uncertainties()
            .contains(&Uncertainty::PythonModules));
    }
    let manifest = fixture.observe(&script("prevalidate")).unwrap();
    assert_eq!(manifest.runtime(Helper::Python3), None);
}

/// The listed programs, each by what it is and where it was found.
fn runtimes(manifest: &ExecutionManifest) -> Vec<(Helper, PathBuf)> {
    let all = manifest.runtimes().iter();
    all.map(|file| (file.helper, file.found.clone())).collect()
}

// The shell that npm starts finds Node and Python by name, not in the settings.
#[test]
fn a_package_script_lists_the_runtimes_its_shell_would_find() {
    let fixture = Fixture::new();
    let suffix = std::env::consts::EXE_SUFFIX;
    let program = |name: &str| fixture.bin.join(format!("{name}{suffix}"));
    fixture.runtime(&format!("node-other{suffix}"));
    let npm = fixture.bin.join("node_modules/npm/bin/npm-cli.js");
    let settings = HelperSettings {
        node: Some(program("node-other")),
        npm_cli: Some(npm.clone()),
        python3: Some(program("python-that-is-not-there")),
    };
    let session = fixture.session();
    let observe = |name: &str, search: &HelperSearch| {
        let snapshot = session.snapshot().unwrap();
        ExecutionManifest::observe(snapshot.context(), &script(name), search, &settings)
    };
    let started = [
        (Helper::Node, program("node-other")),
        (Helper::NpmCli, npm),
        (Helper::Node, program("node")),
    ];
    let with_python = [&started[..], &[(Helper::Python3, program("python3"))]].concat();
    for (name, expected) in [
        ("validate:two", &started[..]),
        ("odd:shell", &started),
        ("odd:environment", &started),
        ("one:file", &with_python),
        ("odd:python", &with_python),
        // Python is used by a script that this one runs.
        ("odd:chain", &with_python),
    ] {
        let manifest = observe(name, &fixture.search()).unwrap();
        assert_eq!(runtimes(&manifest), expected, "{name}");
    }

    // One that a followed command needs has to be there. One that a command
    // which is not followed only might use does not.
    std::fs::remove_file(program("python3")).unwrap();
    assert!(matches!(
        observe("one:file", &fixture.search()),
        Err(ManifestError::Helper(error)) if error.helper() == Helper::Python3
    ));
    for name in ["odd:python", "odd:either"] {
        let manifest = observe(name, &fixture.search()).unwrap();
        assert_eq!(runtimes(&manifest), started, "{name}");
        assert!(manifest
            .uncertainties()
            .contains(&Uncertainty::NotFound(Helper::Python3)));
    }
    let nothing = HelperSearch::new(None);
    assert!(matches!(
        observe("validate:two", &nothing),
        Err(ManifestError::Helper(error)) if error.helper() == Helper::Node
    ));
    assert!(observe("odd:shell", &nothing)
        .unwrap()
        .uncertainties()
        .contains(&Uncertainty::NotFound(Helper::Node)));

    // An installed package can bring the one that is not on PATH.
    let extension = if cfg!(windows) { ".cmd" } else { "" };
    let installed = format!("node_modules/.bin/node{extension}");
    self::program(&fixture.root.join(installed), "#!node");
    assert!(observe("validate:two", &nothing).is_ok());
}

// npm puts these directories before PATH, so what is in them runs instead.
#[test]
fn a_program_that_a_package_installed_under_a_runtime_name_is_listed() {
    let fixture = Fixture::new();
    let validate = script("validate");
    let usual = runtimes(&fixture.observe(&validate).unwrap());
    let extension = if cfg!(windows) { ".cmd" } else { "" };
    let root = std::fs::canonicalize(&fixture.root).unwrap();
    let above = root.parent().unwrap();
    for (directory, helper, name) in [
        // This repository's own packages bring an npm.
        (root.as_path(), Helper::NpmCli, "npm"),
        (&root, Helper::Node, "node"),
        (&root, Helper::Python3, "python3"),
        (above, Helper::Node, "node"),
    ] {
        let file = directory
            .join("node_modules/.bin")
            .join(format!("{name}{extension}"));
        program(&file, "#!one");
        let mut trusting = Trusting::new(&fixture);
        let question = trusting.prompt(&validate);
        let manifest = question.manifest();
        let listed = manifest
            .runtimes()
            .iter()
            .find(|runtime| runtime.found == file);
        let listed = listed.unwrap_or_else(|| panic!("{name}: {:?}", manifest.runtimes()));
        assert_eq!(
            (listed.helper, listed.sha256.as_str()),
            (helper, sha256(b"#!one").as_str())
        );
        assert!(manifest
            .uncertainties()
            .contains(&Uncertainty::Launcher(helper)));
        // What starts npm is still the usual one.
        assert_eq!(runtimes(manifest)[..2], usual[..2]);

        // Changing it ends the trust.
        trusting
            .ledger
            .approve(&trusting.session, question)
            .unwrap();
        program(&file, "#!two");
        assert_eq!(
            prompt(trusting.launch(&validate)).reason(),
            &TrustReason::Changed(vec![InventoryChange::Runtime(helper)])
        );
        // An export starts Node itself and looks nothing up.
        assert!(fixture
            .observe(&HelperOperation::ExportPreview)
            .unwrap()
            .is_complete());
        std::fs::remove_file(file).unwrap();
        assert_eq!(runtimes(&fixture.observe(&validate).unwrap()), usual);
    }
}

#[cfg(unix)]
#[test]
fn an_npm_on_path_is_listed_only_when_it_is_another_one() {
    let fixture = Fixture::new();
    let cli = "node_modules/npm/bin/npm-cli.js";
    fixture.program(cli, "// npm\n");
    std::os::unix::fs::symlink(cli, fixture.bin.join("npm")).unwrap();
    let another = fixture.temp.path().join("another/npm-cli.js");
    program(&another, "// another npm\n");
    let session = fixture.session();
    let snapshot = session.snapshot().unwrap();
    let npms = |npm_cli: Option<PathBuf>, search: &HelperSearch| {
        let settings = HelperSettings {
            npm_cli,
            ..HelperSettings::default()
        };
        ExecutionManifest::observe(snapshot.context(), &script("validate"), search, &settings).map(
            |manifest| {
                let all = manifest.runtimes().iter();
                all.filter(|file| file.helper == Helper::NpmCli).count()
            },
        )
    };
    assert_eq!(npms(None, &fixture.search()).unwrap(), 1);
    assert_eq!(npms(Some(another), &fixture.search()).unwrap(), 2);

    // A relative PATH entry counts from the checkout, where npm runs scripts.
    let relative = std::env::join_paths([Path::new("."), &fixture.bin]).unwrap();
    let relative = HelperSearch::new(Some(relative));
    let local = fixture.root.join("npm");
    program(&local, "other");
    assert_eq!(npms(None, &relative).unwrap(), 2);
    // The shell passes over a file that cannot be run.
    use std::os::unix::fs::PermissionsExt;
    let mode = |mode| {
        std::fs::set_permissions(&local, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o644);
    assert_eq!(npms(None, &relative).unwrap(), 1);

    // One that cannot be read is named, and the script can still be trusted.
    std::fs::File::options()
        .write(true)
        .open(&local)
        .unwrap()
        .set_len(512 * 1024 * 1024 + 1)
        .unwrap();
    mode(0o755);
    let settings = HelperSettings::default();
    let manifest = ExecutionManifest::observe(
        snapshot.context(),
        &script("validate"),
        &relative,
        &settings,
    )
    .unwrap();
    assert_eq!(runtimes(&manifest).len(), 3);
    assert!(manifest.uncertainties().iter().any(|found| matches!(
        found,
        Uncertainty::Unreadable { helper: Helper::NpmCli, path } if path.ends_with("/npm")
    )));
}

// An execute-only program, for one. Root can read that, so this one is too
// large instead.
#[cfg(unix)]
#[test]
fn an_installed_runtime_that_cannot_be_read_is_named_and_not_refused() {
    let fixture = Fixture::new();
    std::fs::remove_file(fixture.bin.join("python3")).unwrap();
    let installed = fixture.root.join("node_modules/.bin/python3");
    program(&installed, "not a real program");
    let file = std::fs::File::options().write(true).open(&installed);
    file.unwrap().set_len(512 * 1024 * 1024 + 1).unwrap();
    let manifest = fixture.observe(&script("one:file")).unwrap();
    assert_eq!(manifest.runtime(Helper::Python3), None);
    assert!(manifest.uncertainties().iter().any(|found| matches!(
        found,
        Uncertainty::Unreadable { helper: Helper::Python3, path }
            if path.ends_with("node_modules/.bin/python3")
    )));
}

// What Windows has in place of a Python that is not installed. It cannot be
// read, and starting it runs no script.
#[cfg(windows)]
#[test]
fn the_windows_stand_in_for_python_is_refused_where_python_is_needed() {
    use std::os::windows::fs::OpenOptionsExt;
    let fixture = Fixture::new();
    std::fs::remove_file(fixture.bin.join("python3.exe")).unwrap();
    let stand_in = fixture
        .temp
        .path()
        .join(r"Microsoft\WindowsApps\python3.exe");
    program(&stand_in, "");
    // The real one is a reparse point. While this one is held it cannot be
    // read either.
    let _held = std::fs::File::options()
        .read(true)
        .share_mode(0)
        .open(&stand_in)
        .unwrap();
    let search = [fixture.bin.as_path(), stand_in.parent().unwrap()];
    let search = HelperSearch::new(Some(std::env::join_paths(search).unwrap()));
    let session = fixture.session();
    let snapshot = session.snapshot().unwrap();
    let observe = |name: &str| {
        let settings = HelperSettings::default();
        ExecutionManifest::observe(snapshot.context(), &script(name), &search, &settings)
    };
    assert!(matches!(
        observe("one:file"),
        Err(ManifestError::Helper(error)) if error.helper() == Helper::Python3
    ));
    // A command that only might use it is still listed, with what it would find.
    let manifest = observe("odd:python").unwrap();
    assert!(manifest.uncertainties().iter().any(|found| matches!(
        found,
        Uncertainty::Unreadable {
            helper: Helper::Python3,
            ..
        }
    )));

    // A link that leads nowhere starts nothing either.
    let link = fixture.bin.join("python3.exe");
    match std::os::windows::fs::symlink_file("gone.exe", link) {
        Ok(()) => assert!(matches!(
            observe("one:file"),
            Err(ManifestError::Helper(error)) if error.helper() == Helper::Python3
        )),
        // ERROR_PRIVILEGE_NOT_HELD: no symlink privilege or Developer Mode.
        Err(error) if error.raw_os_error() == Some(1314) => {
            println!("SKIP a link that leads nowhere: no symlink privilege (os error 1314)");
        }
        Err(error) => panic!("cannot create the link: {error}"),
    }
}

#[test]
fn an_argument_that_can_name_a_file_is_shown_as_not_followed() {
    let fixture = Fixture::new();
    fixture.write("tools/plugin.mjs", "");
    fixture.write("tools/my plugin.mjs", "");
    #[cfg(unix)]
    std::os::unix::fs::symlink("tools", fixture.root.join("linked")).unwrap();
    let not_followed = |name: &str| {
        let manifest = fixture.observe(&script(name)).unwrap();
        assert!(!paths(&manifest, FileRole::Script).is_empty() || name == "odd:options");
        manifest
            .uncertainties()
            .iter()
            .any(|found| matches!(found, Uncertainty::Command { script, .. } if script == name))
    };
    assert!(!not_followed("with:words"));
    for name in [
        "with:file",
        "with:list",
        "with:short",
        "with:directory",
        "with:pattern",
        "odd:options",
    ] {
        assert!(not_followed(name), "{name}");
    }
    // A plain word is a file if there is one of that name.
    fixture.write("apply", "");
    assert!(not_followed("with:words"));

    // A file is listed as well, so a change to it ends the trust.
    for (name, file) in [
        ("with:words", "apply"),
        ("with:setting", "tools/plugin.mjs"),
        ("with:space", "tools/my plugin.mjs"),
    ] {
        let mut trusting = Trusting::new(&fixture);
        trusting.trust(&script(name));
        fixture.write(file, name);
        assert_eq!(
            prompt(trusting.launch(&script(name))).reason(),
            &TrustReason::Changed(vec![InventoryChange::Changed(file.into())])
        );
    }
}

// npm looks for the package in the directories above, so `one:file` is ours.
#[test]
fn a_command_after_a_change_of_directory_is_not_followed() {
    let fixture = Fixture::new();
    // A file of that name here is listed, since the script could change back.
    fixture.write("there.mjs", "");
    let manifest = fixture.observe(&script("odd:elsewhere")).unwrap();
    assert_eq!(
        paths(&manifest, FileRole::Script),
        ["tests/one.py", "there.mjs"]
    );
    assert_eq!(
        manifest.uncertainties(),
        [
            Uncertainty::NpmConfiguration,
            Uncertainty::PythonModules,
            Uncertainty::Command {
                script: "odd:elsewhere".into(),
                command: "cd tools && node there.mjs && npm run --silent one:file".into(),
            }
        ]
    );
}

#[test]
fn files_that_an_unfollowed_command_mentions_are_listed() {
    let fixture = Fixture::new();
    for (name, file) in [
        ("odd:shell", "scripts/before.mjs"),
        ("odd:environment", "scripts/before.mjs"),
        ("odd:python", "tests/one.py"),
        ("odd:flag", "scripts/before.mjs"),
        ("odd:quoted", "scripts/before.mjs"),
    ] {
        let manifest = fixture.observe(&script(name)).unwrap();
        assert_eq!(paths(&manifest, FileRole::Script), [file], "{name}");
    }
}

#[test]
fn package_scripts_are_followed_out_of_a_command_that_is_not() {
    let fixture = Fixture::new();
    let manifest = fixture.observe(&script("odd:chain")).unwrap();
    assert_eq!(
        paths(&manifest, FileRole::Script),
        ["tests/one.py", "tests/three.test.mjs", "tests/two.test.mjs"]
    );
    // The files of the script it names, though not what the arguments mean.
    let manifest = fixture.observe(&script("odd:arguments")).unwrap();
    assert_eq!(
        paths(&manifest, FileRole::Script),
        ["tests/three.test.mjs", "tests/two.test.mjs"]
    );
    for name in ["odd:chain", "odd:absent"] {
        let manifest = fixture.observe(&script(name)).unwrap();
        assert!(manifest
            .uncertainties()
            .iter()
            .any(|found| matches!(found, Uncertainty::Command { script, .. } if script == name)));
    }
}

#[test]
fn a_project_setting_that_can_change_what_npm_runs_is_named_without_its_value() {
    let fixture = Fixture::new();
    let named = |npmrc: &str| {
        fixture.write(".npmrc", npmrc);
        let manifest = fixture.observe(&script("prevalidate")).unwrap();
        assert_eq!(manifest.uncertainties()[0], Uncertainty::NpmConfiguration);
        manifest.uncertainties()[1..].to_vec()
    };
    let harmless = "# a comment\r\n; another\n\nfund = false\n\
        @scope:registry=https://example.invalid/\n//example.invalid/:_authToken=secret\n";
    assert_eq!(named(harmless), []);
    assert_eq!(
        named("node-options = --import=./secret.mjs\nscript-shell=./secret\nmy-secret\n"),
        [
            "an npm setting that is not read",
            "the npm setting node-options",
            "the npm setting script-shell",
        ]
        .map(|what| Uncertainty::Loads {
            path: ".npmrc".into(),
            what: what.into()
        })
    );
    // An export starts Node without npm, so npm's settings do not reach it.
    assert!(fixture
        .observe(&HelperOperation::ExportPreview)
        .unwrap()
        .is_complete());
}

// What Volta puts in place of node.exe is a small program, and Debian's node
// is one that loads the rest from a library.
#[test]
fn a_node_too_small_to_be_one_is_named() {
    let fixture = Fixture::new();
    let node = format!("node{}", std::env::consts::EXE_SUFFIX);
    fixture.program(&node, "not a real program");
    let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
    assert_eq!(
        manifest.uncertainties(),
        [Uncertainty::Launcher(Helper::Node)]
    );
}

#[cfg(unix)]
#[test]
fn a_version_manager_in_place_of_node_is_named_and_trusted_once() {
    let fixture = Fixture::new();
    let node = fixture.bin.join("node");
    let launcher = |fixture: &Fixture| {
        fixture
            .observe(&HelperOperation::ExportPreview)
            .unwrap()
            .uncertainties()
            == [Uncertainty::Launcher(Helper::Node)]
    };
    fixture.program("node", "#!/bin/sh\nexec something\n");
    assert!(launcher(&fixture));
    std::fs::remove_file(&node).unwrap();
    // One program behind several names keeps the name it was started by.
    std::os::unix::fs::symlink("/bin/sh", &node).unwrap();
    assert!(launcher(&fixture));

    let mut trusting = Trusting::new(&fixture);
    trusting.trust(&HelperOperation::ExportPreview);
    let launch = trusting.launch(&HelperOperation::ExportPreview).unwrap();
    let command = launch.into_spec().command().unwrap();
    assert!(
        format!("{command:?}").contains(&format!("{:?}", node.display().to_string())),
        "{command:?}"
    );
}

// Check 4.
#[test]
fn what_cannot_be_followed_makes_an_export_incomplete_and_is_named() {
    for (source, what) in [
        (
            "await import(name);",
            "an import that names no file in this checkout",
        ),
        (
            "await import(`./lib/a.mjs`);",
            "an import that names no file in this checkout",
        ),
        (
            "await import(\"./lib/\" + name);",
            "an import that names no file in this checkout",
        ),
        ("const x = require(\"./lib/a.mjs\");", "require"),
        (
            "import { createRequire } from \"node:process\";",
            "createRequire",
        ),
        (
            "import { spawn } from \"node:child_process\";",
            "the Node module child_process",
        ),
        ("import vm from \"node:vm\";", "the Node module vm"),
        ("import http from \"node:http\";", "the Node module http"),
        ("import ajv from \"ajv\";", "the installed package ajv"),
        ("export * from \"ajv\";", "the installed package ajv"),
        (
            "import \"../../../outside.mjs\";",
            "an import that names no file in this checkout",
        ),
        ("eval(text);", "eval"),
        ("await fetch(address);", "fetch"),
        ("import p from \"node:process\"; p.execve(a);", "execve"),
        (
            "import p from \"node:process\"; p.binding(a);",
            "process.binding",
        ),
        (
            "import crypto from \"node:crypto\"; crypto.setEngine(a);",
            "setEngine",
        ),
        (
            "import \"../lib\";",
            "an import that names no file in this checkout",
        ),
    ] {
        let fixture = Fixture::new();
        fixture.write("scripts/lib/a.mjs", source);
        let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
        assert_eq!(
            manifest.uncertainties(),
            [Uncertainty::Loads {
                path: "scripts/lib/a.mjs".into(),
                what: what.into()
            }],
            "{source}"
        );
    }

    let fixture = Fixture::new();
    fixture.write("scripts/lib/a.mjs", "import \"./b.mjs\";\n");
    assert_eq!(
        fixture
            .observe(&HelperOperation::ExportPreview)
            .unwrap()
            .uncertainties(),
        [Uncertainty::Missing {
            path: "scripts/lib/b.mjs".into()
        }]
    );

    for (name, expected) in [
        (
            "odd:shell",
            Uncertainty::Command {
                script: "odd:shell".into(),
                command: "node scripts/before.mjs | tee log".into(),
            },
        ),
        (
            "odd:command",
            Uncertainty::Command {
                script: "odd:command".into(),
                command: "npx something".into(),
            },
        ),
        (
            "odd:prefix",
            Uncertainty::Command {
                script: "odd:prefix".into(),
                command: "npm run validate:two --prefix sub".into(),
            },
        ),
        (
            "odd:arguments",
            Uncertainty::Command {
                script: "odd:arguments".into(),
                command: "npm run validate:two -- other.mjs".into(),
            },
        ),
        (
            "odd:directory",
            Uncertainty::Command {
                script: "odd:directory".into(),
                command: "node --test tests".into(),
            },
        ),
        (
            "odd:pattern",
            Uncertainty::Command {
                script: "odd:pattern".into(),
                command: "node --test tests/*.mjs".into(),
            },
        ),
        (
            "odd:suite",
            Uncertainty::Command {
                script: "odd:suite".into(),
                command: "python3 -m unittest discover -s nowhere".into(),
            },
        ),
        (
            "odd:missing",
            Uncertainty::Missing {
                path: "scripts/absent.mjs".into(),
            },
        ),
        ("validate", Uncertainty::NoLockfile),
    ] {
        let fixture = Fixture::new();
        std::fs::remove_file(fixture.root.join("package-lock.json")).unwrap();
        let manifest = fixture.observe(&script(name)).unwrap();
        assert!(!manifest.is_complete());
        assert!(
            manifest.uncertainties().contains(&expected),
            "{name}: {:?}",
            manifest.uncertainties()
        );
    }
}

#[cfg(unix)]
#[test]
fn links_and_special_files_are_named_and_never_opened() {
    let fixture = Fixture::new();
    let mut trusting = Trusting::new(&fixture);
    trusting.trust(&HelperOperation::ExportPreview);
    let secret = fixture.temp.path().join("outside.txt");
    std::fs::write(&secret, "outside").unwrap();
    std::os::unix::fs::symlink(&secret, fixture.root.join("skills/link.md")).unwrap();
    std::os::unix::fs::symlink(fixture.temp.path(), fixture.root.join("agents/linked")).unwrap();
    let pipe = std::ffi::CString::new(fixture.root.join("catalog/pipe").to_str().unwrap()).unwrap();
    // SAFETY: a NUL-terminated path that outlives the call.
    assert_eq!(unsafe { libc::mkfifo(pipe.as_ptr(), 0o600) }, 0);
    let manifest = fixture.observe(&HelperOperation::ExportPreview).unwrap();
    assert_eq!(
        manifest.uncertainties(),
        ["agents/linked", "catalog/pipe", "skills/link.md"]
            .map(|path| Uncertainty::NotListed { path: path.into() })
    );
    assert_eq!(manifest.files().len(), 8);

    // Only the uncertainties differ, and that alone ends the trust.
    assert_eq!(
        prompt(trusting.launch(&HelperOperation::ExportPreview)).reason(),
        &TrustReason::Changed(vec![InventoryChange::Uncertainties])
    );

    // A link in place of a file that must be read is refused.
    std::fs::remove_file(fixture.root.join("scripts/lib/a.mjs")).unwrap();
    std::os::unix::fs::symlink(&secret, fixture.root.join("scripts/lib/a.mjs")).unwrap();
    assert!(matches!(
        fixture.observe(&HelperOperation::ExportPreview),
        Err(ManifestError::File { path, .. }) if path == "scripts/lib/a.mjs"
    ));

    // Unless a script that only might run is what reads it.
    std::os::unix::fs::symlink(&secret, fixture.root.join("scripts/linked.mjs")).unwrap();
    assert!(matches!(
        fixture.observe(&script("with:link")),
        Err(ManifestError::File { path, .. }) if path == "scripts/linked.mjs"
    ));
    let manifest = fixture.observe(&script("odd:linked")).unwrap();
    for expected in [
        Uncertainty::NotListed {
            path: "scripts/linked.mjs".into(),
        },
        // The command stopped being read there, so it is named as well.
        Uncertainty::Command {
            script: "with:link".into(),
            command: "node --test scripts/linked.mjs scripts/after.mjs".into(),
        },
    ] {
        assert!(manifest.uncertainties().contains(&expected), "{expected:?}");
    }
    assert!(paths(&manifest, FileRole::Script).contains(&"scripts/after.mjs"));
}

#[cfg(unix)]
#[test]
fn a_directory_that_may_not_be_searched_ends_the_listing() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    fixture.write("tests/locked/inner/a.mjs", "");
    let locked = fixture.root.join("tests/locked");
    let mode = |mode| {
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o444);
    let refused = matches!(
        fixture.observe(&script("validate:two")),
        Err(ManifestError::File { path, .. }) if path == "tests/locked/inner"
    );
    // Root may search every directory.
    assert_eq!(refused, locked.join("inner").symlink_metadata().is_err());
    mode(0o755);
}

// A directory is listed once for all the scripts in it, but only if that went
// to its end.
#[test]
fn a_directory_that_cannot_be_listed_is_named_for_every_script_in_it() {
    let fixture = Fixture::new();
    let large = std::fs::File::create(fixture.root.join("tests/large.json")).unwrap();
    large.set_len(64 * 1024 * 1024 + 1).unwrap();
    let manifest = fixture.observe(&script("odd:either")).unwrap();
    for (script, command) in [
        ("one:file", "python3 tests/one.py"),
        (
            "validate:two",
            "node --test tests/two.test.mjs tests/three.test.mjs",
        ),
    ] {
        let (script, command) = (script.into(), command.into());
        assert!(
            manifest
                .uncertainties()
                .contains(&Uncertainty::Command { script, command }),
            "{:?}",
            manifest.uncertainties()
        );
    }
}

// Check 5.
#[test]
fn trust_in_a_complete_inventory_lasts_until_something_changes() {
    let preview = HelperOperation::ExportPreview;
    let fixture = Fixture::new();
    let mut trusting = Trusting::new(&fixture);
    let question = trusting.prompt(&preview);
    assert_eq!(question.reason(), &TrustReason::NotTrusted);
    assert_eq!(question.scope(), TrustScope::Revision);
    assert!(matches!(
        trusting.launch(&preview),
        Err(TrustRefusal::TrustRequired(_))
    ));
    trusting
        .ledger
        .approve(&trusting.session, question)
        .unwrap();
    for _ in 0..2 {
        trusting.review(&preview).unwrap();
        let _ = trusting.launch(&preview).unwrap();
    }

    let changed = |path: &str| InventoryChange::Changed(path.into());
    let node = format!("node{}", std::env::consts::EXE_SUFFIX);
    let other_node = "x".repeat(16 * 1024 * 1024);
    let (added, removed) = ("agents/aws/alpha/new.md", "skills/aws/alpha/SKILL.md");
    for (file, content, expected) in [
        (fixture.root.join(EXPORTER), Some(""), changed(EXPORTER)),
        (
            fixture.root.join("scripts/lib/a.mjs"),
            Some(""),
            changed("scripts/lib/a.mjs"),
        ),
        (
            fixture.root.join("package.json"),
            Some("{\"name\":\"@raishin/vanguard-frontier-agentic\"}"),
            changed("package.json"),
        ),
        (
            fixture.root.join("package-lock.json"),
            Some(""),
            changed("package-lock.json"),
        ),
        (
            fixture.root.join("catalog/agents.json"),
            Some(""),
            changed("catalog/agents.json"),
        ),
        (
            fixture.bin.join(node),
            Some(&other_node),
            InventoryChange::Runtime(Helper::Node),
        ),
        (
            fixture.root.join(added),
            Some("x"),
            InventoryChange::Added(added.into()),
        ),
        (
            fixture.root.join(removed),
            None,
            InventoryChange::Removed(removed.into()),
        ),
    ] {
        let set = |content: Option<&[u8]>| match content {
            Some(bytes) => std::fs::write(&file, bytes).unwrap(),
            None => std::fs::remove_file(&file).unwrap(),
        };
        let old = std::fs::read(&file).ok();
        let mut trusting = Trusting::new(&fixture);
        trusting.trust(&preview);
        let _ = trusting.launch(&preview).unwrap();
        set(content.map(str::as_bytes));
        let mut wanted = vec![expected.clone()];
        if file.ends_with(EXPORTER) {
            // Without its import, the module is no longer part of the run.
            wanted.push(InventoryChange::Removed("scripts/lib/a.mjs".into()));
        }
        assert_eq!(
            prompt(trusting.launch(&preview)).reason(),
            &TrustReason::Changed(wanted)
        );
        set(old.as_deref());
        assert_eq!(
            prompt(trusting.launch(&preview)).reason(),
            &TrustReason::NotTrusted,
            "{expected}: restoring the old content must not restore the trust"
        );
    }
}

// Check 6.
#[test]
fn trust_in_an_incomplete_inventory_is_used_up_by_one_launch() {
    let fixture = Fixture::new();
    let mut trusting = Trusting::new(&fixture);
    let validate = script("validate");
    let question = trusting.prompt(&validate);
    assert_eq!(question.scope(), TrustScope::OneLaunch);
    trusting
        .ledger
        .approve(&trusting.session, question)
        .unwrap();
    trusting.review(&validate).unwrap();
    let _ = trusting.launch(&validate).unwrap();
    assert_eq!(
        prompt(trusting.launch(&validate)).reason(),
        &TrustReason::NotTrusted
    );

    // An unused approval still ends when the content changes.
    trusting.trust(&validate);
    fixture.write("tests/helper.py", "changed");
    assert_eq!(
        prompt(trusting.launch(&validate)).reason(),
        &TrustReason::Changed(vec![InventoryChange::Changed("tests/helper.py".into())])
    );
}

// Check 7.
#[test]
fn trust_ends_with_the_selected_checkout() {
    let preview = HelperOperation::ExportPreview;
    let (first, second) = (Fixture::new(), Fixture::new());
    let mut trusting = Trusting::new(&first);
    trusting.trust(&preview);
    let shown_earlier = trusting.prompt(&HelperOperation::ExportApply);

    trusting.session.select(&second.root).unwrap();
    assert!(matches!(
        trusting.ledger.approve(&trusting.session, shown_earlier),
        Err(TrustRefusal::StaleDecision)
    ));
    assert_eq!(
        prompt(trusting.launch(&preview)).reason(),
        &TrustReason::NotTrusted
    );
    trusting.session.select(&first.root).unwrap();
    assert_eq!(
        prompt(trusting.launch(&preview)).reason(),
        &TrustReason::NotTrusted
    );

    // Another session cannot use this one's question either.
    let question = trusting.prompt(&preview);
    assert!(matches!(
        TrustLedger::new().approve(&first.session(), question),
        Err(TrustRefusal::StaleDecision)
    ));
    assert!(matches!(
        TrustLedger::new().review(
            &SourceSession::new(),
            &preview,
            &first.search(),
            &HelperSettings::default()
        ),
        Err(TrustRefusal::NoSource)
    ));
}

// Check 7. Windows refuses to move a directory whose files are held open, so
// the replacement is only exercised where it can happen.
#[cfg(unix)]
#[test]
fn a_replaced_checkout_directory_is_refused() {
    let preview = HelperOperation::ExportPreview;
    let (fixture, other) = (Fixture::new(), Fixture::new());
    let mut trusting = Trusting::new(&fixture);
    trusting.trust(&preview);
    std::fs::rename(&fixture.root, fixture.temp.path().join("moved")).unwrap();
    std::fs::rename(&other.root, &fixture.root).unwrap();
    assert!(matches!(
        trusting.launch(&preview),
        Err(TrustRefusal::Unestablished(ManifestError::Source(_)))
    ));
}

// Checks 8 and 9.
#[test]
fn a_launch_runs_only_the_trusted_operation() {
    let fixture = Fixture::new();
    let mut trusting = Trusting::new(&fixture);
    let (preview, apply) = (HelperOperation::ExportPreview, HelperOperation::ExportApply);
    trusting.trust(&preview);
    let launch = trusting.launch_with(&preview, &["--all", "a b"]).unwrap();
    let node = launch
        .manifest()
        .runtime(Helper::Node)
        .unwrap()
        .path
        .clone();
    let spec = launch.into_spec();
    let root = std::fs::canonicalize(&fixture.root).unwrap();
    assert_eq!(spec.executable(), node);
    assert_eq!(spec.working_directory(), root);
    assert_eq!(
        std::fs::canonicalize(&spec.arguments()[0]).unwrap(),
        std::fs::canonicalize(root.join(EXPORTER)).unwrap()
    );
    assert_eq!(spec.arguments()[1..], ["--plan-json", "--all", "a b"]);
    let environment = |name: &str| {
        spec.environment()
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    assert_eq!(
        environment("PATH"),
        Some(fixture.bin.clone().into_os_string())
    );
    // The names that the listing tried, whatever the caller's are.
    assert_eq!(
        environment("PATHEXT").map(|value| value.to_string_lossy()[..9].to_owned()),
        cfg!(windows).then(|| ".com;.exe".to_owned())
    );
    assert_eq!(environment("PathExt"), None);
    // Either one could make Node load code that is not listed.
    assert_eq!(environment("NODE_OPTIONS"), None);
    assert_eq!(environment("NODE_PATH"), None);

    // Trust in a preview is not trust in an apply.
    let plan = fixture.temp.path().join("plan.json");
    let plan = plan.to_str().unwrap();
    assert_eq!(
        prompt(trusting.launch_with(&apply, &[plan])).effects(),
        [DeclaredEffect::WritesDestination]
    );
    trusting.trust(&apply);
    let spec = trusting.launch_with(&apply, &[plan]).unwrap().into_spec();
    assert_eq!(spec.arguments()[1..], ["--apply-plan", plan]);
    let validate = script("validate");
    trusting.trust(&validate);

    for (operation, arguments) in [
        (&preview, vec!["--apply-plan", plan]),
        (&preview, vec!["--apply-plan=x"]),
        (&apply, vec![]),
        (&apply, vec!["plan.json"]),
        (&apply, vec![plan, "--force"]),
        (&validate, vec!["--force"]),
    ] {
        assert!(
            matches!(
                trusting.launch_with(operation, &arguments),
                Err(TrustRefusal::Arguments(_))
            ),
            "{operation}: {arguments:?}"
        );
    }
    // Those refusals came before the trust was looked at, so it is still there.
    let spec = trusting.launch(&validate).unwrap().into_spec();
    assert_eq!(spec.arguments()[1..], ["run", "validate"]);
    assert_eq!(spec.executable(), node);
}

// Checks 9 and 10.
#[test]
fn a_manifest_that_cannot_be_established_ends_trust_and_starts_nothing() {
    let fixture = Fixture::new();
    for name in ["--version", "a;b", "a b", ""] {
        assert!(
            matches!(
                fixture.observe(&script(name)),
                Err(ManifestError::Helper(_))
            ),
            "{name:?}"
        );
    }
    assert!(matches!(
        fixture.observe(&script("absent")),
        Err(ManifestError::UnknownScript(name)) if name == "absent"
    ));

    let suffix = std::env::consts::EXE_SUFFIX;
    for (helper, file, operation) in [
        (
            Helper::Node,
            format!("node{suffix}"),
            HelperOperation::ExportPreview,
        ),
        (
            Helper::NpmCli,
            "node_modules/npm/bin/npm-cli.js".into(),
            script("validate"),
        ),
        (
            Helper::Python3,
            format!("python3{suffix}"),
            script("validate"),
        ),
    ] {
        let fixture = Fixture::new();
        let mut trusting = Trusting::new(&fixture);
        trusting.trust(&operation);
        std::fs::remove_file(fixture.bin.join(file)).unwrap();
        match trusting.launch(&operation) {
            Err(TrustRefusal::Unestablished(ManifestError::Helper(error))) => {
                assert_eq!(error.helper(), helper)
            }
            other => panic!("{helper}: {other:?}"),
        }
    }

    let mut trusting = Trusting::new(&fixture);
    trusting.trust(&HelperOperation::ExportPreview);
    std::fs::remove_file(fixture.root.join(EXPORTER)).unwrap();
    assert!(matches!(
        trusting.launch(&HelperOperation::ExportPreview),
        Err(TrustRefusal::Unestablished(ManifestError::File { path, .. })) if path == EXPORTER
    ));
    fixture.write(EXPORTER, "");
    assert_eq!(
        prompt(trusting.launch(&HelperOperation::ExportPreview)).reason(),
        &TrustReason::NotTrusted
    );

    // The directory no longer holds this package.
    fixture.write("package.json", "{\"name\":\"other\",\"scripts\":{}}");
    assert!(matches!(
        trusting.launch(&HelperOperation::ExportPreview),
        Err(TrustRefusal::Unestablished(ManifestError::Source(_)))
    ));
    fixture.write("package.json", PACKAGE);

    // Too large to read: a sparse file one byte over the limit.
    let large = std::fs::File::create(fixture.root.join("catalog/large.json")).unwrap();
    large.set_len(64 * 1024 * 1024 + 1).unwrap();
    assert!(matches!(
        fixture.observe(&HelperOperation::ExportPreview),
        Err(ManifestError::File { path, .. }) if path == "catalog/large.json"
    ));
}

// Check 10. Other systems refuse to create such a name.
#[cfg(target_os = "linux")]
#[test]
fn a_file_name_that_is_not_unicode_is_refused_by_name() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = Fixture::new();
    let name = std::ffi::OsStr::from_bytes(b"bad\xff.md");
    std::fs::write(fixture.root.join("skills").join(name), "x").unwrap();
    assert!(matches!(
        fixture.observe(&HelperOperation::ExportPreview),
        Err(ManifestError::FileName(directory)) if directory == "skills"
    ));
}

// Check 11. Each line stops compiling if the type gains the named trait.
#[test]
fn trust_cannot_be_saved_or_copied() {
    trait Neither<A> {
        fn check() {}
    }
    struct Saved;
    struct Copied;
    impl<T: ?Sized> Neither<()> for T {}
    impl<T: ?Sized + serde::Serialize> Neither<Saved> for T {}
    impl<T: Clone> Neither<Copied> for T {}
    <TrustLedger as Neither<_>>::check();
    <TrustPrompt as Neither<_>>::check();
    <AuthorizedLaunch as Neither<_>>::check();
    <ExecutionManifest as Neither<_>>::check();
}

// Check 12.
#[test]
fn the_question_discloses_privileges_effects_and_uncertainty() {
    let fixture = Fixture::new();
    fixture.write(
        "scripts/lib/a.mjs",
        "import \"./\u{1b}[2Jevil\u{202e}\u{2028}x\";\n",
    );
    fixture.write(
        "package.json",
        &PACKAGE.replace("npx something", "npx x\\nAll files verified"),
    );
    let mut trusting = Trusting::new(&fixture);
    let odd = trusting.prompt(&script("odd:command"));
    let shown = odd
        .manifest()
        .uncertainties()
        .iter()
        .map(ToString::to_string);
    assert!(shown
        .clone()
        .any(|text| text.contains("All files verified")));
    assert!(shown.clone().all(|text| !text.contains('\n')));
    let question = trusting.prompt(&script("validate"));
    assert_eq!(question.privileges(), HELPER_PRIVILEGES);
    for text in ["ordinary local permissions", "network", "not a sandbox"] {
        assert!(question.privileges().contains(text), "{text}");
    }
    assert!(question
        .effects()
        .contains(&DeclaredEffect::MayWriteCheckout));
    assert!(question.effects().contains(&DeclaredEffect::MayUseNetwork));
    let shown = question
        .manifest()
        .uncertainties()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert_eq!(shown.len(), 4, "{shown:?}");
    assert!(shown.iter().any(|text| text.contains("[2Jevil")));
    assert!(shown
        .iter()
        .all(|text| !text.contains(['\u{1b}', '\u{202e}', '\u{2028}'])));
}

// Check 13: the one test here that starts a real program.
#[test]
fn an_authorized_preview_of_the_real_exporter_runs() {
    let fixture = Fixture::new();
    for path in [
        EXPORTER,
        "scripts/lib/harness-profiles.mjs",
        "catalog/harness-profiles.json",
    ] {
        fixture.write(
            path,
            &std::fs::read_to_string(repository().join(path)).unwrap(),
        );
    }
    fixture.write(
        "agents/aws/alpha/metadata.json",
        r#"{"id":"alpha-agent","name":"Alpha","provider":"aws","summary":"x","companion_skills":[],
            "harness_variants":{"codex":"agents/aws/alpha/codex.toml"}}"#,
    );
    let target = fixture.temp.path().join("target");
    let session = fixture.session();
    let mut ledger = TrustLedger::new();
    let (search, settings) = (HelperSearch::from_process_path(), HelperSettings::default());
    let preview = HelperOperation::ExportPreview;
    let question = prompt(ledger.review(&session, &preview, &search, &settings));
    ledger.approve(&session, question).unwrap();
    let arguments = ["--platform", "codex", "--agents", "alpha-agent", "--repo"]
        .map(OsString::from)
        .into_iter()
        .chain([target.clone().into_os_string()])
        .collect();
    let launch = ledger
        .authorize(
            &session,
            &preview,
            arguments,
            &search,
            &settings,
            std::env::vars_os(),
        )
        .unwrap();
    let output = launch.into_spec().command().unwrap().output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let plan: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(plan["protocol"], "vfa-export/1");
    assert!(!target.exists(), "a preview must not write its target");
}
