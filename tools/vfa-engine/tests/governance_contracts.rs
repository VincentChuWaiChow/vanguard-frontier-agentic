use std::path::{Path, PathBuf};
use tempfile::TempDir;
use vfa_engine::headless::{ReportInputStatus, ReportProducer, ReportRequest, ReportService};
use vfa_engine::models::report::{OutputFormat, ReportType};

struct Fixture {
    _temp: TempDir,
    root: PathBuf,
    workspace: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("source");
        let workspace = temp.path().join("alpha");
        std::fs::create_dir_all(root.join("catalog")).unwrap();
        std::fs::create_dir_all(&workspace).unwrap();
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/catalog");
        for name in [
            "agents.json",
            "skills.json",
            "rules.json",
            "mcp-references.json",
            "install-roles.json",
            "asset-integrity.json",
        ] {
            std::fs::copy(source.join(name), root.join("catalog").join(name)).unwrap();
        }
        std::fs::write(
            root.join("registry.toml"),
            format!(
                "[[workspace]]\npath = {}\nname = \"alpha\"\n",
                toml_path(&workspace)
            ),
        )
        .unwrap();
        std::fs::write(root.join("policy.toml"), "").unwrap();
        Self {
            _temp: temp,
            root,
            workspace,
        }
    }
    fn request(&self) -> ReportRequest {
        ReportRequest {
            catalog_root: self.root.clone(),
            registry_path: self.root.join("registry.toml"),
            policy_path: self.root.join("policy.toml"),
            index_path: self.root.join("unused.db"),
            report_types: vec![
                ReportType::Coverage,
                ReportType::Violations,
                ReportType::Drift,
            ],
            format: OutputFormat::Json,
            workspace_filter: None,
            allow_empty_policy: false,
            producer: ReportProducer {
                name: "test".into(),
                version: "1".into(),
            },
        }
    }
}
/// Encode a fixture path as a TOML string value (the `toml` crate picks a basic,
/// literal or multi-line form as the text needs). Rust `Debug` output is not TOML:
/// it escapes some code points as `\u{..}`, which a TOML parser rejects.
/// A non-UTF-8 temp path cannot be written to TOML at all, so it fails loudly here.
fn toml_path(path: &Path) -> String {
    let text = path
        .to_str()
        .unwrap_or_else(|| panic!("fixture path {path:?} is not UTF-8; TOML cannot hold it"));
    toml::Value::String(text.to_owned()).to_string()
}
#[test]
fn review_regression_empty_registered_configuration_is_not_filtered_empty() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};

    let fixture = Fixture::new();
    let registry = fixture.root.join("registry.toml");
    let configured = std::fs::read(&registry).unwrap();
    std::fs::write(&registry, "workspace = []\n").unwrap();
    let request = fixture.request();
    let snapshot = GovernanceSnapshot::generate(&request, 1, 1, None);
    let quality = &snapshot.report().quality;
    assert_eq!(quality.registry, ReportInputStatus::Current);
    assert_eq!(quality.expected_workspaces, 0);
    assert_eq!(quality.workspaces, ReportInputStatus::NotConfigured);
    assert_eq!(snapshot.status(), GovernanceStatus::NotConfigured);
    assert!(!quality.legacy_scores_complete);
    for report in [ReportType::Coverage, ReportType::Violations] {
        assert_eq!(
            quality.for_report(&report),
            ReportInputStatus::NotConfigured
        );
    }

    std::fs::write(&registry, configured).unwrap();
    let mut filtered = request;
    filtered.workspace_filter = Some("no-matching-registered-workspace".into());
    // Zero evaluated rules is not current policy evidence without the waiver.
    filtered.allow_empty_policy = true;
    let result = ReportService::generate(&filtered);
    assert_eq!(result.quality.expected_workspaces, 0);
    assert_eq!(result.quality.workspaces, ReportInputStatus::Current);
    assert!(result.quality.legacy_scores_complete);
}

#[cfg(unix)]
#[test]
fn review_regression_unlistable_root_preserves_independently_readable_assets() {
    use std::os::unix::fs::PermissionsExt;

    struct RestorePermissions(PathBuf, std::fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, self.1.clone());
        }
    }

    let fixture = Fixture::new();
    std::fs::create_dir(fixture.workspace.join(".claude")).unwrap();
    let asset = fixture.workspace.join(".claude/aws-iam-review-agent.md");
    let bytes = b"# VFA-EXPORT: {\"id\":\"aws-iam-review-agent\",\"version\":\"0.1.0\"}\nfixture\n";
    std::fs::write(&asset, bytes).unwrap();
    let before = ReportService::generate(&fixture.request());
    assert_eq!(before.scans[0].assets.len(), 1);
    // The registry resolves workspace roots canonically (scanner errors name
    // ResolvedWorkspace.canonical_path); macOS temp dirs sit behind /var -> /private/var.
    let canonical_workspace = std::fs::canonicalize(&fixture.workspace).unwrap();
    let _restore = RestorePermissions(
        fixture.workspace.clone(),
        std::fs::metadata(&fixture.workspace).unwrap().permissions(),
    );
    std::fs::set_permissions(&fixture.workspace, std::fs::Permissions::from_mode(0o111)).unwrap();
    assert!(
        std::fs::read_dir(&fixture.workspace).is_err(),
        "this permission contract requires an unprivileged test process"
    );
    assert_eq!(std::fs::read(&asset).unwrap(), bytes);
    let after = ReportService::generate(&fixture.request());
    assert_eq!(after.scans[0].assets.len(), 1);
    assert_eq!(after.scans[0].assets[0].asset_id, "aws-iam-review-agent");
    assert_eq!(after.payload["coverage"], before.payload["coverage"]);
    assert_eq!(after.quality.workspaces, ReportInputStatus::Partial);
    assert!(after.scans[0]
        .errors
        .iter()
        .any(|error| error.path == canonical_workspace && error.operation == "read_workspace"));
}

#[test]
fn existing_report_must_not_call_failed_harness_a_successful_empty_scan() {
    let f = Fixture::new();
    std::fs::write(f.workspace.join(".claude"), "not a directory").unwrap();
    let result = ReportService::generate(&f.request());
    assert_eq!(result.quality.workspaces, ReportInputStatus::Unavailable);
}

#[test]
fn single_scan_observation_distinguishes_empty_missing_and_mixed_files() {
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    use vfa_engine::models::workspace::{ResolvedWorkspace, WorkspaceStatus};
    let f = Fixture::new();
    let ws = ResolvedWorkspace {
        canonical_path: f.workspace.clone(),
        name: "alpha".into(),
        team: None,
        tags: vec![],
        status: WorkspaceStatus::Available,
    };
    let scanner = WorkspaceScanner::new(1);
    let index = CatalogIndex::new([("agent.md".into(), "agent".into(), None)]);
    let empty = scanner.observe_workspace(&ws, &index);
    assert!(empty.errors.is_empty());
    assert_eq!(empty.successful_directories, 1);
    assert!(empty.assets.is_empty());
    std::fs::create_dir(f.workspace.join(".claude")).unwrap();
    std::fs::write(
        f.workspace.join(".claude/agent.md"),
        "# VFA-EXPORT: {\"id\":\"agent\",\"version\":\"1\"}\nbody",
    )
    .unwrap();
    // A dangling link resolves to nothing, so it is absent (the rule of
    // catalog/loader.rs and gates/dag.rs), not a failed input. A FIFO is
    // present but unusable, so it stays a failed input.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("absent", f.workspace.join(".claude/broken.md")).unwrap();
        make_fifo(&f.workspace.join(".claude/pipe.md"));
    }
    let mixed = scanner.observe_workspace(&ws, &index);
    assert_eq!(mixed.assets.len(), 1);
    assert!(mixed.assets[0].confirmed);
    assert_eq!(mixed.successful_files, 1);
    #[cfg(unix)]
    {
        assert_eq!(mixed.errors.len(), 1, "{:?}", mixed.errors);
        assert!(mixed.errors[0].path.ends_with("pipe.md"));
        assert_eq!(mixed.errors[0].detail, "not a regular file");
        assert_eq!(mixed.expected_files, 2);
    }
    assert_eq!(scanner.scan_workspace(&ws, &index), mixed.assets);
    std::fs::remove_dir_all(&f.workspace).unwrap();
    let missing = scanner.observe_workspace(&ws, &index);
    assert_eq!(missing.errors.len(), 1);
    assert_eq!(missing.successful_directories, 0);
}

fn scanned_workspace(path: &Path) -> vfa_engine::models::workspace::ResolvedWorkspace {
    vfa_engine::models::workspace::ResolvedWorkspace {
        canonical_path: path.to_path_buf(),
        name: "alpha".into(),
        team: None,
        tags: vec![],
        status: vfa_engine::models::workspace::WorkspaceStatus::Available,
    }
}

const SCANNED_AGENT: &str = "# VFA-EXPORT: {\"id\":\"agent\",\"version\":\"1\"}\nbody";

#[cfg(unix)]
#[test]
fn review_regression_dangling_harness_links_are_absent_not_failed_scans() {
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    let f = Fixture::new();
    let ws = &f.workspace;
    let scanner = WorkspaceScanner::new(1);
    let index = CatalogIndex::new([("agent.md".into(), "agent".into(), None)]);
    std::fs::create_dir(ws.join(".claude")).unwrap();
    std::fs::write(ws.join(".claude/agent.md"), SCANNED_AGENT).unwrap();
    // Dangling links where a harness directory or its subdirectory belongs:
    // nothing resolves there, so each is absent, as at the base's is_dir().
    std::os::unix::fs::symlink("../shared-skills", ws.join(".claude/skills")).unwrap();
    std::os::unix::fs::symlink("gone", ws.join(".cursor")).unwrap();
    std::fs::create_dir(ws.join(".kiro")).unwrap();
    std::os::unix::fs::symlink("gone", ws.join(".kiro/agents")).unwrap();
    let scan = scanner.observe_workspace(&scanned_workspace(ws), &index);
    assert!(scan.errors.is_empty(), "{:?}", scan.errors);
    assert_eq!(scan.assets.len(), 1);
    assert_eq!((scan.expected_files, scan.successful_files), (1, 1));
    // The workspace root, .claude and .kiro.
    assert_eq!(
        (scan.expected_directories, scan.successful_directories),
        (3, 3)
    );
    // Something that resolves but is not a directory stays a present input
    // that failed (existing_report_must_not_call_failed_harness_a_successful_empty_scan).
    std::fs::write(ws.join(".codex"), "not a directory").unwrap();
    let scan = scanner.observe_workspace(&scanned_workspace(ws), &index);
    assert_eq!(scan.errors.len(), 1, "{:?}", scan.errors);
    assert!(scan.errors[0].path.ends_with(".codex"));
    assert_eq!(scan.errors[0].operation, "read_directory");
}

#[test]
fn review_regression_same_id_copies_keep_the_base_traversal_order() {
    use sha2::Digest;
    use std::collections::HashMap;
    use vfa_engine::federation::coverage::CoverageEngine;
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    let f = Fixture::new();
    let ws = &f.workspace;
    let header = "# VFA-EXPORT: {\"id\":\"agents/aws/foo\",\"version\":\"1.0.0\"}";
    let current = format!("{header}\nCURRENT\n");
    std::fs::create_dir(ws.join(".cursor")).unwrap();
    std::fs::write(ws.join(".cursor/foo.md"), format!("{header}\nSTALE\n")).unwrap();
    std::fs::create_dir_all(ws.join(".claude/agents")).unwrap();
    std::fs::write(ws.join(".claude/agents/foo.md"), &current).unwrap();
    let index = CatalogIndex::new([("agents/aws/foo".into(), "agents/aws/foo".into(), None)]);
    let assets = WorkspaceScanner::new(1).scan_workspace(&scanned_workspace(ws), &index);
    let order: Vec<_> = assets
        .iter()
        .map(|asset| asset.workspace_path.strip_prefix(ws).unwrap().to_path_buf())
        .collect();
    // Every top-level harness directory first, then every agents/ and
    // skills/ subdirectory, as the base traversed them; coverage keeps the
    // last copy, so this order decides the cell.
    assert_eq!(
        order,
        [
            PathBuf::from(".cursor/foo.md"),
            PathBuf::from(".claude/agents/foo.md")
        ]
    );
    assert!(assets.iter().all(|asset| asset.confirmed));
    let hash: String = sha2::Sha256::digest(current.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let matrix = CoverageEngine::build_matrix(
        &["agents/aws/foo".to_string()],
        &[(ws.clone(), assets)],
        &HashMap::from([("agents/aws/foo".to_string(), hash)]),
        &HashMap::new(),
    );
    assert_eq!(
        matrix
            .workspace_scores
            .values()
            .copied()
            .collect::<Vec<_>>(),
        [100.0]
    );
}

#[test]
fn review_regression_same_id_copies_in_one_directory_are_ordered_by_path() {
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    let f = Fixture::new();
    let ws = &f.workspace;
    std::fs::create_dir(ws.join(".claude")).unwrap();
    // Enough same-id copies, created in a scrambled order (7 is coprime to
    // 24), that a directory listing in creation, reverse-creation or hash
    // order is unlikely to come back sorted by chance.
    let names: Vec<String> = (0..24).map(|n| format!("copy-{n:02}.md")).collect();
    for n in 0..24 {
        let name = &names[(n * 7) % 24];
        std::fs::write(ws.join(".claude").join(name), SCANNED_AGENT).unwrap();
    }
    let index = CatalogIndex::new([("agent.md".into(), "agent".into(), None)]);
    let assets = WorkspaceScanner::new(1).scan_workspace(&scanned_workspace(ws), &index);
    let listed: Vec<String> = assets
        .iter()
        .map(|asset| {
            asset
                .workspace_path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(listed, names);
}

#[cfg(unix)]
#[test]
fn review_regression_unread_kiro_text_entries_are_not_scan_inputs() {
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    let f = Fixture::new();
    let ws = &f.workspace;
    std::fs::create_dir_all(ws.join(".kiro/agents")).unwrap();
    std::fs::write(ws.join(".kiro/agents/agent.md"), SCANNED_AGENT).unwrap();
    // `.txt` is only a Kiro layout signal and is never read, so neither a
    // dangling one nor a special file is an expected or failed input.
    std::os::unix::fs::symlink("gone", ws.join(".kiro/notes.txt")).unwrap();
    make_fifo(&ws.join(".kiro/agents/steering.txt"));
    let index = CatalogIndex::new([("agent.md".into(), "agent".into(), None)]);
    let scan = WorkspaceScanner::new(1).observe_workspace(&scanned_workspace(ws), &index);
    assert!(scan.errors.is_empty(), "{:?}", scan.errors);
    assert_eq!((scan.expected_files, scan.successful_files), (1, 1));
    assert_eq!(scan.assets.len(), 1);
}

#[test]
fn review_regression_scanner_bounds_harness_file_reads() {
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    let f = Fixture::new();
    let ws = &f.workspace;
    std::fs::create_dir_all(ws.join(".claude/agents")).unwrap();
    std::fs::write(ws.join(".claude/agents/agent.md"), SCANNED_AGENT).unwrap();
    // Sparse, so the fixture costs no disk; above the 20 MiB catalog-file cap
    // the scanner reads through.
    std::fs::File::create(ws.join(".claude/agents/huge.md"))
        .unwrap()
        .set_len(32 << 20)
        .unwrap();
    let index = CatalogIndex::new([("agent.md".into(), "agent".into(), None)]);
    let scan = WorkspaceScanner::new(1).observe_workspace(&scanned_workspace(ws), &index);
    assert_eq!((scan.expected_files, scan.successful_files), (2, 1));
    assert_eq!(scan.errors.len(), 1, "{:?}", scan.errors);
    assert!(scan.errors[0].path.ends_with("huge.md"));
    assert_eq!(scan.errors[0].operation, "read_file");
    assert!(
        scan.errors[0].detail.contains("too large"),
        "{:?}",
        scan.errors[0]
    );
    assert_eq!(scan.assets.len(), 1);
}

/// A FIFO swapped in after the type check must not block the scan: the read
/// opens without blocking and checks the type on the handle it reads. The
/// swap timing is not controlled, so without that guard this hangs only once
/// a swap lands between check and open (it did within a few thousand
/// iterations in review); with it, no interleaving can block.
#[cfg(unix)]
#[test]
fn review_regression_fifo_swapped_in_after_the_type_check_does_not_block_the_scan() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    let f = Fixture::new();
    let ws = f.workspace.clone();
    std::fs::create_dir_all(ws.join(".claude/agents")).unwrap();
    let target = ws.join(".claude/agents/agent.md");
    std::fs::write(&target, SCANNED_AGENT).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let swapper = {
        let stop = Arc::clone(&stop);
        let (regular, fifo, target) = (ws.join("regular"), ws.join("fifo"), target.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                std::fs::write(&regular, SCANNED_AGENT).unwrap();
                std::fs::rename(&regular, &target).unwrap();
                make_fifo(&fifo);
                std::fs::rename(&fifo, &target).unwrap();
            }
        })
    };
    let (sender, receiver) = std::sync::mpsc::channel();
    let scanned = ws.clone();
    std::thread::spawn(move || {
        let scanner = WorkspaceScanner::new(1);
        let index = CatalogIndex::new([("agent.md".into(), "agent".into(), None)]);
        for _ in 0..20_000 {
            scanner.observe_workspace(&scanned_workspace(&scanned), &index);
        }
        let _ = sender.send(());
    });
    let finished = receiver.recv_timeout(std::time::Duration::from_secs(60));
    stop.store(true, Ordering::Relaxed);
    assert!(
        finished.is_ok(),
        "the scan blocked opening a FIFO swapped in after its type check"
    );
    swapper.join().unwrap();
}

#[test]
fn review_regression_unreadable_harness_directory_logs_its_cause() {
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    use vfa_engine::workspace::harness_layout::HarnessDir;
    #[derive(Clone)]
    struct Capture(Arc<Mutex<Vec<u8>>>);
    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let f = Fixture::new();
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&bytes);
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Capture(Arc::clone(&output)))
        .finish();
    let absent = f.workspace.join("absent");
    let cause = std::fs::read_dir(&absent).unwrap_err().to_string();
    tracing::subscriber::with_default(subscriber, || {
        WorkspaceScanner::new(1).scan_harness_dir(
            &f.workspace,
            &HarnessDir::Claude,
            &absent,
            &CatalogIndex::new([]),
        );
    });
    let text = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
    assert!(text.contains(&cause), "{text}");
}

#[test]
fn report_quality_counts_and_exclusions_are_from_the_content_scan() {
    let f = Fixture::new();
    std::fs::create_dir(f.workspace.join(".claude")).unwrap();
    std::fs::write(
        f.workspace.join(".claude/aws-iam-review-agent.md"),
        "# VFA-EXPORT: {\"id\":\"aws-iam-review-agent\",\"version\":\"0.1.0\"}\nchanged",
    )
    .unwrap();
    std::fs::write(f.workspace.join(".cursor"), "bad harness").unwrap();
    let result = ReportService::generate(&f.request());
    assert_eq!(result.quality.workspaces, ReportInputStatus::Partial);
    assert_eq!(result.quality.successful_workspaces, 0);
    assert_eq!(result.scans.len(), 1);
    assert_eq!(result.scans[0].assets.len(), 1);
    assert_eq!(result.scans[0].errors.len(), 1);
    assert!(result.scans[0].errors[0].path.ends_with(".cursor"));
    assert!(!result.quality.legacy_scores_complete);
    assert_eq!(result.payload["coverage"]["total_workspaces"], 1);
    // Stored scan is an owned observation, not a filesystem-dependent accessor.
    std::fs::remove_dir_all(&f.workspace).unwrap();
    assert_eq!(result.scans[0].assets.len(), 1);
}

#[test]
fn snapshot_stale_retains_original_provenance_but_never_crosses_request_or_source() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let f = Fixture::new();
    let mut request = f.request();
    // The fixture policy has zero rules; only the waiver makes it current.
    request.allow_empty_policy = true;
    let first = GovernanceSnapshot::generate(&request, 1, 7, None);
    assert_eq!(first.status(), GovernanceStatus::Current);
    let original = first.report().provenance.observed_at.clone();
    std::fs::write(&request.policy_path, "invalid [").unwrap();
    let failed = GovernanceSnapshot::generate(&request, 1, 7, Some(&first));
    assert_eq!(failed.status(), GovernanceStatus::Stale);
    assert_eq!(failed.report().provenance.observed_at, original);
    assert_eq!(
        failed.attempt().quality.policy,
        ReportInputStatus::Unavailable
    );
    let source_changed = GovernanceSnapshot::generate(&request, 2, 7, Some(&failed));
    assert_eq!(source_changed.status(), GovernanceStatus::Partial);
    let generation_changed = GovernanceSnapshot::generate(&request, 1, 8, Some(&failed));
    assert_eq!(generation_changed.status(), GovernanceStatus::Partial);
    let mut changed = request.clone();
    changed.workspace_filter = Some("does-not-match".into());
    let request_changed = GovernanceSnapshot::generate(&changed, 1, 7, Some(&failed));
    assert_eq!(request_changed.status(), GovernanceStatus::Partial);
    std::fs::remove_file(&request.policy_path).unwrap();
    let absent = GovernanceSnapshot::generate(&request, 1, 7, None);
    assert_eq!(absent.status(), GovernanceStatus::Partial);
    assert_eq!(
        absent.report().quality.policy,
        ReportInputStatus::NotConfigured
    );
}

#[test]
fn two_fixed_workspaces_have_exact_coverage_drift_and_suppressed_policy_results() {
    use serde_json::json;
    let f = Fixture::new();
    let beta = f.workspace.parent().unwrap().join("beta");
    std::fs::create_dir_all(beta.join(".claude")).unwrap();
    std::fs::create_dir_all(f.workspace.join(".claude")).unwrap();
    std::fs::write(f.root.join("registry.toml"), format!("[[workspace]]\npath = {}\nname = \"alpha\"\n[[workspace]]\npath = {}\nname = \"beta\"\n", toml_path(&f.workspace), toml_path(&beta))).unwrap();
    let agents: serde_json::Value =
        serde_json::from_slice(&std::fs::read(f.root.join("catalog/agents.json")).unwrap())
            .unwrap();
    std::fs::write(
        f.root.join("catalog/agents.json"),
        serde_json::to_vec(&json!([agents[0], agents[1]])).unwrap(),
    )
    .unwrap();
    for name in ["skills.json", "rules.json", "mcp-references.json"] {
        std::fs::write(f.root.join("catalog").join(name), "[]").unwrap();
    }
    let alpha_content =
        "# VFA-EXPORT: {\"id\":\"aws-iam-review-agent\",\"version\":\"0.1.0\"}\nalpha copy\n";
    // Independent fixed digest from the fixture bytes, not from the scanner.
    let alpha_hash = "7cc4391839bba04a433b70528012002879daf72c842b4e14d2e87a35f07d8dea";
    std::fs::write(
        f.workspace.join(".claude/aws-iam-review-agent.md"),
        alpha_content,
    )
    .unwrap();
    std::fs::write(
        beta.join(".claude/aws-s3-security-agent.md"),
        "# VFA-EXPORT: {\"id\":\"aws-s3-security-agent\",\"version\":\"0.2.0\"}\nchanged s3\n",
    )
    .unwrap();
    std::fs::write(f.root.join("catalog/asset-integrity.json"), serde_json::to_vec(&json!({"manifest_version":1,"algorithm":"sha256","scope":{"trees":[],"root_files":[]},"trees":[],"root_files":[{"path":"aws-iam-review-agent","sha256":alpha_hash,"bytes":1},{"path":"aws-s3-security-agent","sha256":"0000000000000000000000000000000000000000000000000000000000000000","bytes":1}],"aggregate_sha256":"fixture"})).unwrap()).unwrap();
    std::fs::write(
        f.root.join("policy.toml"),
        include_str!("fixtures/governance/policy.toml"),
    )
    .unwrap();
    let result = ReportService::generate(&f.request());
    assert_eq!(result.quality.workspaces, ReportInputStatus::Current);
    assert_eq!(result.quality.expected_workspaces, 2);
    assert_eq!(result.quality.successful_workspaces, 2);
    assert!(result.quality.legacy_scores_complete);
    assert_eq!(
        result
            .scans
            .iter()
            .map(|scan| scan.assets.len())
            .collect::<Vec<_>>(),
        [1, 1]
    );
    assert_eq!(
        result.payload["coverage"],
        json!({"total_assets":2,"total_workspaces":2,"aggregate_coverage_score":"25.0%","workspace_scores":[{"workspace":"alpha","coverage_score":"50.0%"},{"workspace":"beta","coverage_score":"0.0%"}]})
    );
    // The registry resolves workspace roots canonically; the row names the file.
    let drifted = std::fs::canonicalize(&beta)
        .unwrap()
        .join(".claude")
        .join("aws-s3-security-agent.md");
    // actual_hash: the first 12 hex of the beta fixture bytes' SHA-256, computed
    // independently of the scanner (as alpha_hash above).
    assert_eq!(
        result.payload["drift"],
        json!({"total_drifted":1,"content_drift_count":1,"version_drift_count":0,"records":[{"asset_id":"aws-s3-security-agent","workspace_path":drifted.display().to_string(),"expected_hash":"000000000000","actual_hash":"985fd2031efd","kind":"content_drift","status":"[DRIFT] content_drift"}]})
    );
    // alpha's suppressed require-s3 is not evaluated: 1 alpha + 2 beta results.
    assert_eq!(
        result.payload["violations"],
        json!({"rules_evaluated":3,"total_violations":1,"critical_count":1,"warning_count":0,"violations":[{"workspace":"beta","rule_id":"require-iam","severity":"critical","status":"[FAIL] require-iam","details":"asset 'aws-iam-review-agent' is not installed"}],"ranked_workspaces":[{"workspace":"beta","compliance_score":50.0},{"workspace":"alpha","compliance_score":100.0}]})
    );
    assert_eq!(result.exit_code, 1);
}

#[test]
fn mixed_workspace_failures_name_every_exclusion_and_keep_denominators() {
    let f = Fixture::new();
    let missing = f.workspace.parent().unwrap().join("missing");
    std::fs::write(f.root.join("registry.toml"), format!("[[workspace]]\npath = {}\nname = \"alpha\"\n[[workspace]]\npath = {}\nname = \"missing\"\n", toml_path(&f.workspace), toml_path(&missing))).unwrap();
    let result = ReportService::generate(&f.request());
    assert_eq!(result.quality.workspaces, ReportInputStatus::Partial);
    assert_eq!(result.quality.expected_workspaces, 2);
    assert_eq!(result.quality.available_workspaces, 1);
    assert_eq!(result.quality.successful_workspaces, 1);
    assert!(!result.quality.legacy_scores_complete);
    assert_eq!(result.scans[1].workspace, missing);
    assert_eq!(result.scans[1].errors.len(), 1);
    assert_eq!(result.scans[1].errors[0].operation, "read_workspace");
    assert_eq!(
        result.provenance.workspaces[1].status,
        ReportInputStatus::Unavailable
    );
    assert!(result.provenance.workspaces[1].diagnostic.is_some());
    // Legacy payload still includes its historical two-workspace denominator.
    assert_eq!(result.payload["coverage"]["total_workspaces"], 2);
}

#[test]
fn absent_unreadable_and_invalid_policy_and_registry_are_not_healthy_zeros() {
    let f = Fixture::new();
    let request = f.request();
    std::fs::remove_file(&request.registry_path).unwrap();
    let absent = ReportService::generate(&request);
    assert_eq!(absent.quality.registry, ReportInputStatus::NotConfigured);
    assert_eq!(absent.quality.workspaces, ReportInputStatus::NotConfigured);
    assert!(!absent.quality.legacy_scores_complete);
    std::fs::write(&request.registry_path, "invalid [").unwrap();
    let invalid = ReportService::generate(&request);
    assert_eq!(invalid.quality.registry, ReportInputStatus::Unavailable);
    assert_eq!(invalid.quality.workspaces, ReportInputStatus::Unavailable);
    std::fs::remove_file(&request.policy_path).unwrap();
    let absent = ReportService::generate(&request);
    assert_eq!(absent.quality.policy, ReportInputStatus::NotConfigured);
    std::fs::create_dir(&request.policy_path).unwrap();
    let unreadable = ReportService::generate(&request);
    assert_eq!(unreadable.quality.policy, ReportInputStatus::Unavailable);
    assert!(!unreadable.quality.legacy_scores_complete);
}

#[test]
fn unknown_required_role_marks_an_otherwise_valid_policy_partial() {
    let f = Fixture::new();
    std::fs::write(
        f.root.join("policy.toml"),
        r#"[[rule]]
id = "require-iam"
type = "require_asset"
asset_id = "aws-iam-review-agent"
severity = "warning"
scope = "all"
description = "IAM review is required"

[[rule]]
id = "require-unknown-role"
type = "require_role"
role_id = "nonexistent-role-xyz"
severity = "warning"
scope = "all"
description = "The required role is not in the catalog"
"#,
    )
    .unwrap();
    let result = ReportService::generate(&f.request());
    assert_eq!(result.quality.policy, ReportInputStatus::Partial);
    let expected = "[vfa-tui] policy rule 'require-unknown-role': required_role \
                    'nonexistent-role-xyz' not found in catalog";
    assert!(
        result.diagnostics.iter().any(|line| line == expected),
        "{:?}",
        result.diagnostics
    );
}

#[test]
fn repeated_failed_refresh_is_bounded_and_success_replaces_stale_data() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let f = Fixture::new();
    let mut request = f.request();
    // The fixture policy has zero rules; only the waiver makes it current.
    request.allow_empty_policy = true;
    let mut snapshot = GovernanceSnapshot::generate(&request, 4, 2, None);
    let original = snapshot.report().provenance.observed_at.clone();
    std::fs::write(f.workspace.join(".claude"), "bad harness").unwrap();
    for _ in 0..10 {
        snapshot = GovernanceSnapshot::generate(&request, 4, 2, Some(&snapshot));
        assert_eq!(snapshot.status(), GovernanceStatus::Stale);
        assert_eq!(snapshot.report().provenance.observed_at, original);
        assert_eq!(snapshot.attempt().scans[0].errors.len(), 1);
    }
    std::fs::remove_file(f.workspace.join(".claude")).unwrap();
    let recovered = GovernanceSnapshot::generate(&request, 4, 2, Some(&snapshot));
    assert_eq!(recovered.status(), GovernanceStatus::Current);
    assert!(recovered.report().scans[0].errors.is_empty());
}

#[test]
fn policy_quality_is_report_specific_and_zero_selected_workspaces_is_current_empty() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let f = Fixture::new();
    let mut request = f.request();
    request.report_types = vec![ReportType::Coverage, ReportType::Drift];
    std::fs::write(&request.policy_path, "invalid [").unwrap();
    let invalid = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(invalid.status(), GovernanceStatus::Current);
    assert_eq!(invalid.sections()["coverage"], ReportInputStatus::Current);
    assert_eq!(
        invalid.attempt().quality.policy,
        ReportInputStatus::Unavailable
    );
    assert!(invalid.attempt().quality.legacy_scores_complete);
    request.report_types.push(ReportType::Violations);
    let mixed = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(mixed.status(), GovernanceStatus::Partial);
    assert_eq!(
        mixed.sections()["violations"],
        ReportInputStatus::Unavailable
    );
    assert_eq!(mixed.sections()["coverage"], ReportInputStatus::Current);
    std::fs::remove_file(&request.policy_path).unwrap();
    let absent = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(absent.status(), GovernanceStatus::Partial);
    assert_eq!(
        absent.sections()["violations"],
        ReportInputStatus::NotConfigured
    );
    request.report_types = vec![ReportType::Coverage];
    request.workspace_filter = Some("no-match".into());
    let empty = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(empty.status(), GovernanceStatus::Current);
    assert_eq!(empty.report().quality.expected_workspaces, 0);
    assert_eq!(empty.report().quality.successful_workspaces, 0);
    assert_eq!(
        empty.report().quality.workspaces,
        ReportInputStatus::Current
    );
    assert_eq!(empty.report().payload["data"]["total_workspaces"], 0);
    request.report_types = vec![ReportType::Violations];
    let policy_only = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(policy_only.status(), GovernanceStatus::NotConfigured);
}

#[test]
fn legacy_layout_warning_is_preserved_without_a_second_directory_scan() {
    use std::io::Write;
    use std::sync::{Arc, Mutex};
    use vfa_engine::federation::scanner::{CatalogIndex, WorkspaceScanner};
    use vfa_engine::workspace::harness_layout::HarnessDir;
    #[derive(Clone)]
    struct Capture(Arc<Mutex<Vec<u8>>>);
    impl Write for Capture {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let f = Fixture::new();
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&bytes);
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Capture(Arc::clone(&output)))
        .finish();
    let scanner = WorkspaceScanner::new(1);
    let index = CatalogIndex::new([]);
    tracing::subscriber::with_default(subscriber, || {
        // Successfully empty and failed directories retain the legacy warning.
        scanner.scan_harness_dir(&f.workspace, &HarnessDir::Claude, &f.workspace, &index);
        scanner.scan_harness_dir(
            &f.workspace,
            &HarnessDir::Claude,
            &f.workspace.join("absent"),
            &index,
        );
        std::fs::write(f.workspace.join("notes.txt"), "kiro layout signal").unwrap();
        scanner.scan_harness_dir(&f.workspace, &HarnessDir::Kiro, &f.workspace, &index);
    });
    let text = String::from_utf8(bytes.lock().unwrap().clone()).unwrap();
    assert_eq!(
        text.matches("harness directory does not match expected layout — skipping")
            .count(),
        2
    );
    assert!(text.contains("absent"));
    assert!(text.contains(".claude"));
}

/// Request over the healthy fixture. The empty-policy waiver keeps the exit
/// code attributable to the requested sections alone.
fn gates_request(f: &Fixture, report_types: Vec<ReportType>) -> ReportRequest {
    let mut request = f.request();
    request.report_types = report_types;
    request.allow_empty_policy = true;
    request
}

/// Generates on a worker so a gate configuration that blocks the read fails
/// this test instead of hanging the suite.
fn generate_or_fail_on_block(
    request: ReportRequest,
    previous: vfa_engine::engine::governance::GovernanceSnapshot,
    case: &str,
) -> vfa_engine::engine::governance::GovernanceSnapshot {
    use vfa_engine::engine::governance::GovernanceSnapshot;
    let (sender, receiver) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let _ = sender.send(GovernanceSnapshot::generate(
            &request,
            1,
            1,
            Some(&previous),
        ));
    });
    let snapshot = receiver
        .recv_timeout(std::time::Duration::from_secs(10))
        .unwrap_or_else(|_| panic!("{case}: reading the gate configuration blocked generation"));
    worker.join().unwrap();
    snapshot
}

/// Replaces a gate source with a present but unusable one.
type BreakConfig = fn(&Path);

#[cfg(unix)]
fn make_fifo(path: &Path) {
    let fifo = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: CString is NUL terminated and valid through this call; mode has no memory effects.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
}

#[test]
fn review_regression_failed_gates_toml_read_keeps_last_good_gates_as_stale() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let cases: Vec<(&str, BreakConfig)> = vec![
        ("malformed", |path| {
            std::fs::write(path, "[[gate]\nname = \"oops\"").unwrap()
        }),
        ("directory", |path| std::fs::create_dir(path).unwrap()),
        #[cfg(unix)]
        ("fifo", make_fifo),
        // Present (lstat succeeds) but unresolvable for a reason other than
        // absence: ELOOP. Only NotFound means absent.
        #[cfg(unix)]
        ("symlink loop", |path| {
            std::os::unix::fs::symlink(path.file_name().unwrap(), path).unwrap()
        }),
    ];
    for (case, break_config) in cases {
        let f = Fixture::new();
        let request = gates_request(&f, vec![ReportType::Gates]);
        // A different fallback gate set: a present gates.toml must never be
        // silently replaced by package.json inference.
        std::fs::write(
            f.root.join("package.json"),
            r#"{"scripts": {"validate:fallback": "true"}}"#,
        )
        .unwrap();
        let gates = f.root.join("gates.toml");
        std::fs::write(&gates, "[[gate]]\nname = \"lint\"\ncommand = \"npm\"\n").unwrap();
        let good = GovernanceSnapshot::generate(&request, 1, 1, None);
        assert_eq!(good.status(), GovernanceStatus::Current, "{case}");
        assert_eq!(good.sections()["gates"], ReportInputStatus::Current);
        assert_eq!(good.report().payload["data"]["total_gates"], 1, "{case}");
        assert_eq!(good.report().exit_code, 0, "{case}");

        std::fs::remove_file(&gates).unwrap();
        break_config(&gates);
        let failed = generate_or_fail_on_block(request, good, case);
        // The failed read is the attempt's evidence, with its legacy error
        // payload and operational exit code unchanged...
        assert!(
            failed.attempt().payload["data"]["error"].is_string(),
            "{case}: {}",
            failed.attempt().payload
        );
        assert_eq!(failed.attempt().exit_code, 2, "{case}");
        assert!(!failed.attempt().quality.legacy_scores_complete, "{case}");
        // ...but it is not current, so it cannot replace the last-good report.
        assert_eq!(
            failed.sections()["gates"],
            ReportInputStatus::Unavailable,
            "{case}"
        );
        assert_eq!(failed.status(), GovernanceStatus::Stale, "{case}");
        let retained = &failed.report().payload["data"];
        assert_eq!(retained["total_gates"], 1, "{case}");
        assert_eq!(retained["gates"][0]["name"], "lint", "{case}");
        assert!(retained.get("error").is_none(), "{case}: {retained}");
        assert_eq!(failed.report().exit_code, 0, "{case}");
    }
}

/// A gates.toml link whose target sits in an unsearchable directory is present
/// but cannot be stat'ed (EACCES), so it is unavailable, not absent.
#[cfg(unix)]
#[test]
fn review_regression_unlistable_gates_toml_target_keeps_last_good_gates_as_stale() {
    use std::os::unix::fs::PermissionsExt;
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};

    struct RestorePermissions(PathBuf);
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o700));
        }
    }

    let f = Fixture::new();
    let request = gates_request(&f, vec![ReportType::Gates]);
    std::fs::write(
        f.root.join("package.json"),
        r#"{"scripts": {"validate:fallback": "true"}}"#,
    )
    .unwrap();
    let private = f.root.join("private");
    std::fs::create_dir(&private).unwrap();
    std::fs::write(
        private.join("gates.toml"),
        "[[gate]]\nname = \"lint\"\ncommand = \"npm\"\n",
    )
    .unwrap();
    let gates = f.root.join("gates.toml");
    std::os::unix::fs::symlink("private/gates.toml", &gates).unwrap();
    let good = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(good.status(), GovernanceStatus::Current);
    assert_eq!(good.report().payload["data"]["gates"][0]["name"], "lint");

    let _restore = RestorePermissions(private.clone());
    std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert!(
        std::fs::metadata(&gates).is_err(),
        "this permission contract requires an unprivileged test process"
    );
    let failed = generate_or_fail_on_block(request, good, "unsearchable target");
    assert!(
        failed.attempt().payload["data"]["error"].is_string(),
        "{}",
        failed.attempt().payload
    );
    assert_eq!(failed.sections()["gates"], ReportInputStatus::Unavailable);
    assert_eq!(failed.status(), GovernanceStatus::Stale);
    assert_eq!(failed.report().payload["data"]["gates"][0]["name"], "lint");
}

#[test]
fn review_regression_failed_package_json_gate_inference_keeps_last_good_gates_as_stale() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let cases: Vec<(&str, BreakConfig)> = vec![
        ("malformed", |path| {
            std::fs::write(path, "{\"scripts\": ").unwrap()
        }),
        ("directory", |path| std::fs::create_dir(path).unwrap()),
        #[cfg(unix)]
        ("fifo", make_fifo),
    ];
    for (case, break_config) in cases {
        let f = Fixture::new();
        let request = gates_request(&f, vec![ReportType::Gates]);
        // No gates.toml: gates are inferred from package.json validate:* scripts.
        let package = f.root.join("package.json");
        std::fs::write(&package, r#"{"scripts": {"validate:lint": "eslint ."}}"#).unwrap();
        let good = GovernanceSnapshot::generate(&request, 1, 1, None);
        assert_eq!(good.status(), GovernanceStatus::Current, "{case}");
        assert_eq!(good.report().payload["data"]["total_gates"], 1, "{case}");
        assert!(
            !good
                .attempt()
                .diagnostics
                .iter()
                .any(|line| line.contains("gate inference")),
            "{case}"
        );

        std::fs::remove_file(&package).unwrap();
        break_config(&package);
        let failed = generate_or_fail_on_block(request, good, case);
        // The legacy payload and exit code keep their historical empty result...
        assert_eq!(failed.attempt().payload["data"]["total_gates"], 0, "{case}");
        assert_eq!(failed.attempt().exit_code, 0, "{case}");
        // ...but an unreadable gate source is not a current zero-gate report,
        // and the run names why.
        assert_eq!(
            failed.sections()["gates"],
            ReportInputStatus::Unavailable,
            "{case}"
        );
        assert!(
            failed
                .attempt()
                .diagnostics
                .iter()
                .any(|line| line.starts_with("[vfa-tui] gate inference error: ")
                    && line.contains("package.json")),
            "{case}: {:?}",
            failed.attempt().diagnostics
        );
        assert_eq!(failed.status(), GovernanceStatus::Stale, "{case}");
        assert_eq!(failed.report().payload["data"]["total_gates"], 1, "{case}");
        assert_eq!(
            failed.report().payload["data"]["gates"][0]["name"],
            "validate:lint",
            "{case}"
        );
    }
}

#[test]
fn absent_gate_configuration_keeps_its_current_inferred_or_empty_result() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let f = Fixture::new();
    let request = gates_request(&f, vec![ReportType::Gates]);
    // Neither gates.toml nor package.json: the historical empty gate set.
    let empty = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(empty.status(), GovernanceStatus::Current);
    assert_eq!(empty.report().payload["data"]["total_gates"], 0);
    assert_eq!(empty.report().exit_code, 0);
    // No gates.toml with a readable package.json: documented inference.
    std::fs::write(
        f.root.join("package.json"),
        r#"{"scripts": {"validate:lint": "eslint .", "build": "tsc"}}"#,
    )
    .unwrap();
    let inferred = GovernanceSnapshot::generate(&request, 1, 1, None);
    assert_eq!(inferred.status(), GovernanceStatus::Current);
    assert_eq!(inferred.report().payload["data"]["total_gates"], 1);
    assert!(inferred.report().quality.legacy_scores_complete);
    // A dangling gates.toml link resolves to nothing: absent, as before.
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("missing.toml", f.root.join("gates.toml")).unwrap();
        let dangling = GovernanceSnapshot::generate(&request, 1, 1, None);
        assert_eq!(dangling.status(), GovernanceStatus::Current);
        assert_eq!(
            dangling.report().payload["data"]["gates"][0]["name"],
            "validate:lint"
        );
    }
}

#[test]
fn gate_configuration_quality_is_report_specific_and_reaches_all() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let f = Fixture::new();
    std::fs::write(f.root.join("gates.toml"), "[[gate]\nname = \"oops\"").unwrap();
    // A broken gate configuration does not degrade reports that never read it.
    let other = GovernanceSnapshot::generate(
        &gates_request(&f, vec![ReportType::Coverage, ReportType::Integrity]),
        1,
        1,
        None,
    );
    assert_eq!(other.status(), GovernanceStatus::Current);
    assert!(other.report().quality.legacy_scores_complete);
    // `All` includes the gates section, so it carries the failed observation.
    let all = GovernanceSnapshot::generate(&gates_request(&f, vec![ReportType::All]), 1, 1, None);
    assert_eq!(all.sections()["gates"], ReportInputStatus::Unavailable);
    assert_eq!(all.sections()["coverage"], ReportInputStatus::Current);
    assert_eq!(all.status(), GovernanceStatus::Partial);
    assert!(!all.report().quality.legacy_scores_complete);
}

#[test]
fn review_regression_fixture_registry_paths_are_toml_encoded() {
    // Temp paths follow TMPDIR, so the fixture must encode any UTF-8 path.
    for text in [
        "/tmp/e\u{301}/alpha",
        "/tmp/a\u{ad}b/alpha",
        "/tmp/quote\"back\\slash/alpha",
        "/tmp/tab\tbell\u{7}/alpha",
    ] {
        let encoded = toml_path(Path::new(text));
        let parsed: toml::Table = toml::from_str(&format!("path = {encoded}\n"))
            .unwrap_or_else(|error| panic!("{text:?} encoded as {encoded}: {error}"));
        assert_eq!(parsed["path"].as_str(), Some(text));
    }
}

#[test]
fn review_regression_policy_deletion_is_a_successful_refresh_never_stale_old_data() {
    use vfa_engine::engine::governance::{GovernanceSnapshot, GovernanceStatus};
    let f = Fixture::new();
    let mut request = f.request();
    // The fixture policy has zero rules; only the waiver makes it current.
    request.allow_empty_policy = true;
    let first = GovernanceSnapshot::generate(&request, 1, 7, None);
    assert_eq!(first.status(), GovernanceStatus::Current);
    assert_eq!(first.report().quality.policy, ReportInputStatus::Current);

    // Mixed request: absent policy is NOT_CONFIGURED, a successful observation.
    std::fs::remove_file(&request.policy_path).unwrap();
    let mut deleted = GovernanceSnapshot::generate(&request, 1, 7, Some(&first));
    for _ in 0..3 {
        assert_eq!(deleted.status(), GovernanceStatus::Partial);
        assert_eq!(
            deleted.sections()["violations"],
            ReportInputStatus::NotConfigured
        );
        assert_eq!(deleted.sections()["coverage"], ReportInputStatus::Current);
        assert_eq!(
            deleted.report().quality.policy,
            ReportInputStatus::NotConfigured
        );
        assert!(std::ptr::eq(deleted.report(), deleted.attempt()));
        deleted = GovernanceSnapshot::generate(&request, 1, 7, Some(&deleted));
    }
    // A later failure retains the post-deletion observation, never pre-deletion data.
    std::fs::write(&request.policy_path, "invalid [").unwrap();
    let invalid = GovernanceSnapshot::generate(&request, 1, 7, Some(&deleted));
    assert_eq!(invalid.status(), GovernanceStatus::Stale);
    assert_eq!(
        invalid.attempt().quality.policy,
        ReportInputStatus::Unavailable
    );
    assert_eq!(
        invalid.report().quality.policy,
        ReportInputStatus::NotConfigured
    );

    // Violations-only request: the same deletion, then the same failure.
    let mut only = request.clone();
    only.report_types = vec![ReportType::Violations];
    std::fs::write(&request.policy_path, "").unwrap();
    let current = GovernanceSnapshot::generate(&only, 1, 7, None);
    assert_eq!(current.status(), GovernanceStatus::Current);
    std::fs::remove_file(&request.policy_path).unwrap();
    let absent = GovernanceSnapshot::generate(&only, 1, 7, Some(&current));
    assert_eq!(absent.status(), GovernanceStatus::NotConfigured);
    assert!(std::ptr::eq(absent.report(), absent.attempt()));
    std::fs::write(&request.policy_path, "invalid [").unwrap();
    let invalid = GovernanceSnapshot::generate(&only, 1, 7, Some(&absent));
    assert_eq!(
        invalid.attempt().quality.policy,
        ReportInputStatus::Unavailable
    );
    assert_ne!(
        invalid.report().quality.policy,
        ReportInputStatus::Current,
        "data from before the policy deletion must not come back"
    );
}
