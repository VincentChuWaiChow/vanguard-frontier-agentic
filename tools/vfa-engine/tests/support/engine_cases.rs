//! Shared fixed domain compatibility cases for both frontend consumer graphs.
//! Expected JSON is hand-reviewed data: tests must never rewrite or infer it.

use std::error::Error;
use std::path::Path;

use serde_json::json;

use serde_json::Value;
use vfa_engine::catalog::loader;
use vfa_engine::catalog::store::{CatalogStore, EdgeKind, ReloadOutcome};
use vfa_engine::error::TuiError;
use vfa_engine::models::{Agent, Harness, Provider, Skill};
use vfa_engine::search::fuzzy::SearchEngine;

pub type TestResult = Result<(), Box<dyn Error>>;

const CATALOG_FILES: [&str; 6] = [
    "agents.json",
    "skills.json",
    "mcp-references.json",
    "rules.json",
    "install-roles.json",
    "asset-integrity.json",
];

/// The canonical catalog already contains SAP; unknown values must still fail.
pub fn provider_catalog_sap_roundtrip_preserves_strict_unknown_rejection() -> TestResult {
    for id in ["sap", "aws", "azure", "oci", "multi-cloud", "velero"] {
        let provider: Provider = serde_json::from_value(json!(id))?;
        assert_eq!(serde_json::to_value(provider)?, json!(id));
        assert_eq!(provider.to_string(), id);
    }
    for unknown in ["not-a-provider", "SAP", "sap ", "sap/hana", "sap-cloud"] {
        assert!(
            serde_json::from_value::<Provider>(json!(unknown)).is_err(),
            "{unknown}"
        );
    }
    Ok(())
}

fn read_expected(path: &Path) -> Result<Value, Box<dyn Error>> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

fn load_fixture(fixture_root: &Path) -> CatalogStore {
    let store = CatalogStore::load(fixture_root);
    assert!(store.load_errors.is_empty(), "{:?}", store.load_errors);
    store
}

fn agent_ids(agents: &[Agent]) -> Vec<&str> {
    agents.iter().map(|agent| agent.id.as_str()).collect()
}

fn search_ids<'a>(agents: &'a [Agent], indices: &[usize]) -> Vec<&'a str> {
    indices
        .iter()
        .map(|&index| agents[index].id.as_str())
        .collect()
}

// Compare the complete stable value, not a subset of keys or a production-derived
// digest. Extra/missing keys and nested changes all invalidate the same oracle.
fn matches_contract(actual: &Value, expected: &Value) -> bool {
    actual == expected
}

fn observe(store: &CatalogStore) -> Result<Value, Box<dyn Error>> {
    let mut roles: Vec<_> = store.roles.keys().collect();
    roles.sort();
    let alpha = store.agent_by_id("alpha-agent").ok_or("missing alpha")?;
    let beta = store.agent_by_id("Beta-agent").ok_or("missing Beta")?;
    let beta_value = serde_json::to_value(beta)?;
    let mut defaults = serde_json::Map::new();
    for field in [
        "companion_skills",
        "execution_tier",
        "lifecycle",
        "harness_variants",
        "author",
        "version",
        "provider_coverage",
    ] {
        defaults.insert(
            field.to_owned(),
            beta_value
                .get(field)
                .ok_or("missing serialized field")?
                .clone(),
        );
    }
    let mut edges: Vec<_> = store
        .dependency_edges()
        .into_iter()
        .map(|(from, to, kind)| {
            let kind = match kind {
                EdgeKind::AgentSkill => "AgentSkill",
                EdgeKind::RoleAgent => "RoleAgent",
                EdgeKind::AgentMcp => "AgentMcp",
                EdgeKind::AgentRule => "AgentRule",
            };
            (from, to, kind)
        })
        .collect();
    // Edge iteration traverses a HashMap; its order is not a public guarantee.
    edges.sort();
    let groups: Vec<_> = store
        .agents_for_role_by_provider("reviewer")
        .into_iter()
        .map(|(provider, agents)| {
            (
                provider,
                agents.iter().map(|a| a.id.clone()).collect::<Vec<_>>(),
            )
        })
        .collect();
    let mut engine = SearchEngine::new();
    let mut searches = serde_json::Map::new();
    for (name, query, provider, harness) in [
        ("combined", "IAM", Some("AWS"), Some("CODEX")),
        ("provider", "", Some("aws"), None),
        ("harness", "", None, Some("cursor")),
        ("unicode", "café", None, None),
        ("none", "zzzzzzzzzz", None, None),
        ("cleared", "", None, None),
    ] {
        let indices = engine.search_agents(query, &store.agents, provider, harness);
        searches.insert(name.to_owned(), json!(search_ids(&store.agents, &indices)));
    }
    let skill_indices = engine.search_skills("café", &store.skills);
    let skill_ids = skill_indices
        .iter()
        .map(|&i| store.skills[i].id.as_str())
        .collect::<Vec<_>>();
    searches.insert("skill".to_owned(), json!(skill_ids));
    Ok(json!({
        "collections": {
            "agents": agent_ids(&store.agents),
            "skills": store.skills.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            "mcp_refs": store.mcp_refs.iter().map(|m| m.id.as_str()).collect::<Vec<_>>(),
            "rules": store.rules.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            "roles": roles, "providers": store.provider_count(),
            "all_assets": store.all_asset_ids()
        },
        "alpha_detail": alpha,
        "default_agent_fields": defaults,
        "role_members": store.agents_for_role("reviewer").iter().map(|a| a.id.as_str()).collect::<Vec<_>>(),
        "role_groups": groups, "edges": edges, "search": searches
    }))
}

pub fn public_domain_imports_and_fixed_catalog_contract(fixture_root: &Path) -> TestResult {
    let store = load_fixture(fixture_root);
    let expected = read_expected(&fixture_root.join("expected.json"))?;
    let actual = observe(&store)?;
    assert!(
        matches_contract(&actual, &expected),
        "actual: {actual:#}\nexpected: {expected:#}"
    );
    assert_eq!(store.agent_count(), 3);
    assert_eq!(store.skill_count(), 1);
    assert_eq!(store.role_catalog_version, "fixture-1");
    assert_eq!(store.role_catalog_description, "Compatibility role catalog");
    assert_eq!(store.content_hashes.len(), 6);
    // Explicitly retain both re-exported and concrete public model API paths.
    let alpha: &Agent = store.agent_by_id("alpha-agent").ok_or("missing alpha")?;
    let skill: &Skill = store.skill_by_id("identity-skill").ok_or("missing skill")?;
    assert_eq!(alpha.provider, Provider::Aws);
    assert_eq!(alpha.harnesses, [Harness::Codex]);
    assert_eq!(skill.production_allowed, Some(false));
    assert_eq!(
        skill.companion_agents.as_deref(),
        Some(["alpha-agent".to_owned()].as_slice())
    );
    assert!(store.agent_by_id("ALPHA-AGENT").is_none());
    assert!(store.skill_by_id("missing").is_none());
    assert!(store.agents_for_role("missing").is_empty());
    let zeta = serde_json::to_value(store.agent_by_id("zeta-agent").ok_or("missing zeta")?)?;
    assert_eq!(zeta["companion_skills"], json!([]));
    let integrity = store.integrity.as_ref().ok_or("missing integrity")?;
    assert_eq!(integrity.manifest_version, 1);
    assert_eq!(integrity.algorithm, "sha256");
    Ok(())
}

pub fn same_oracle_rejects_payload_schema_order_and_missing_fixture_mutants(
    fixture_root: &Path,
) -> TestResult {
    let actual = observe(&load_fixture(fixture_root))?;
    let expected = read_expected(&fixture_root.join("expected.json"))?;
    assert!(matches_contract(&actual, &expected));
    let mut payload = expected.clone();
    payload["alpha_detail"]["provider_coverage"]["regions"][0] = json!("wrong-region");
    assert!(!matches_contract(&actual, &payload));
    let mut schema = expected.clone();
    schema
        .as_object_mut()
        .ok_or("expected object")?
        .remove("search");
    assert!(!matches_contract(&actual, &schema));
    let mut order = expected;
    order["collections"]["agents"] = json!(["Beta-agent", "alpha-agent", "zeta-agent"]);
    assert!(!matches_contract(&actual, &order));
    let temp = tempfile::tempdir()?;
    assert!(read_expected(&temp.path().join("absent.json")).is_err());
    Ok(())
}

pub fn catalog_schema_rejects_unknown_fields_and_wrong_discriminator(
    fixture_root: &Path,
) -> TestResult {
    let expected = read_expected(&fixture_root.join("expected.json"))?;
    let mut unknown = expected["alpha_detail"].clone();
    unknown["unrecognized_contract_field"] = json!(true);
    assert!(serde_json::from_value::<Agent>(unknown).is_err());
    let mut wrong_type = expected["alpha_detail"].clone();
    wrong_type["type"] = json!("skill");
    assert!(serde_json::from_value::<Agent>(wrong_type).is_err());
    Ok(())
}

fn copy_catalog(fixture_root: &Path, destination: &Path) -> TestResult {
    std::fs::create_dir(destination.join("catalog"))?;
    for filename in CATALOG_FILES {
        std::fs::copy(
            fixture_root.join("catalog").join(filename),
            destination.join("catalog").join(filename),
        )?;
    }
    Ok(())
}

pub fn malformed_collection_preserves_other_collections_and_reload_retains_last_good(
    fixture_root: &Path,
) -> TestResult {
    let temp = tempfile::tempdir()?;
    copy_catalog(fixture_root, temp.path())?;
    let mut store = CatalogStore::load(temp.path());
    assert!(store.load_errors.is_empty());
    let agents_path = temp.path().join("catalog/agents.json");
    assert!(matches!(
        store.reload_file(&agents_path),
        ReloadOutcome::Unchanged
    ));
    std::fs::write(&agents_path, "not JSON")?;
    assert!(matches!(
        store.reload_file(&agents_path),
        ReloadOutcome::RetainedPrevious { .. }
    ));
    assert_eq!(
        agent_ids(&store.agents),
        ["alpha-agent", "Beta-agent", "zeta-agent"]
    );
    let reloaded = CatalogStore::load(temp.path());
    assert!(reloaded.agents.is_empty());
    assert!(matches!(
        reloaded.load_errors.as_slice(),
        [TuiError::CatalogParse { .. }]
    ));
    assert_eq!(reloaded.skills.len(), 1);
    assert_eq!(reloaded.mcp_refs.len(), 1);
    assert_eq!(reloaded.rules.len(), 1);
    assert_eq!(reloaded.roles.len(), 1);
    Ok(())
}

pub fn missing_catalog_file_is_an_error_not_a_healthy_empty_collection(
    _fixture_root: &Path,
) -> TestResult {
    let temp = tempfile::tempdir()?;
    let (agents, errors) = loader::load_agents(temp.path());
    assert!(agents.is_empty());
    assert!(matches!(
        errors.as_slice(),
        [TuiError::CatalogNotFound { .. }]
    ));
    Ok(())
}

// ---------------------------------------------------------------------------
// Special-file safety of the shared-engine loaders (R11.6, task 1.6): a FIFO,
// a directory or a symlink at a user-controlled path must neither block nor be
// misclassified. Every call that could block runs on a worker thread bounded
// by `SPECIAL_FILE_TIMEOUT`, so a regression fails instead of hanging; the
// integrity lease case below, which waits out the shared open's 46 s of
// retries, has its own 90 s bound.
// ---------------------------------------------------------------------------

#[cfg(unix)]
const SPECIAL_FILE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

#[cfg(unix)]
fn within_timeout<T: Send + 'static>(
    what: &str,
    call: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Box<dyn Error>> {
    within_bound(SPECIAL_FILE_TIMEOUT, "blocked on a FIFO", what, call)
}

#[cfg(unix)]
fn within_bound<T: Send + 'static>(
    bound: std::time::Duration,
    blocked: &str,
    what: &str,
    call: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Box<dyn Error>> {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(call());
    });
    match receiver.recv_timeout(bound) {
        Ok(value) => Ok(value),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            Err(format!("{what}: {blocked} (no result within {bound:?})").into())
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            Err(format!("{what}: worker thread panicked").into())
        }
    }
}

/// A missing `mkfifo` is a failure, never a skip.
#[cfg(unix)]
fn make_fifo(path: &Path) -> TestResult {
    let status = std::process::Command::new("mkfifo").arg(path).status()?;
    if !status.success() {
        return Err(format!("mkfifo {} failed: {status}", path.display()).into());
    }
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Integrity on Unix: a FIFO or device that opens at a listed path is `Fail`
/// with no hash.
/// The `/dev/zero` row pins that it is not read to its end, since that read
/// never ends; it does not pin that no byte is read. A path that cannot be
/// opened (absent, a socket) or read (on Linux,
/// `/proc/self/mem`), or a directory, stays `Missing` with no hash, the legacy
/// row; the report service counts a present one unreadable, not absent.
/// Symlinks are followed as before.
#[cfg(unix)]
pub fn integrity_classifies_special_files_without_blocking() -> TestResult {
    use vfa_engine::federation::integrity::{self, IntegrityStatus};
    use vfa_engine::models::{AssetIntegrity, IntegrityFile, IntegrityScope};

    let temp = tempfile::tempdir()?;
    let root = temp.path().to_path_buf();
    let content = b"listed asset\n";
    let hash = sha256_hex(content);
    std::fs::write(root.join("a-regular"), content)?;
    make_fifo(&root.join("c-fifo"))?;
    std::fs::create_dir(root.join("d-dir"))?;
    std::os::unix::fs::symlink(root.join("a-regular"), root.join("e-link"))?;
    std::os::unix::fs::symlink(root.join("nowhere"), root.join("f-dangling"))?;
    std::os::unix::fs::symlink("/dev/null", root.join("g-device"))?;
    std::os::unix::fs::symlink("/dev/zero", root.join("g-endless"))?;
    drop(std::os::unix::net::UnixListener::bind(
        root.join("h-socket"),
    )?);

    // On Linux, also a regular file whose read fails: `/proc/self/mem` reads
    // EIO at offset 0. Where it cannot be opened (no /proc, or a process that
    // is not dumpable), the row is still `Missing`, through the open instead.
    let read_error = cfg!(target_os = "linux");
    if read_error {
        std::os::unix::fs::symlink("/proc/self/mem", root.join("i-readerr"))?;
    }

    let expected: Vec<_> = [
        ("a-regular", IntegrityStatus::Pass, Some(hash.clone())),
        ("b-absent", IntegrityStatus::Missing, None),
        ("c-fifo", IntegrityStatus::Fail, None),
        ("d-dir", IntegrityStatus::Missing, None),
        ("e-link", IntegrityStatus::Pass, Some(hash.clone())),
        ("f-dangling", IntegrityStatus::Missing, None),
        ("g-device", IntegrityStatus::Fail, None),
        ("g-endless", IntegrityStatus::Fail, None),
        ("h-socket", IntegrityStatus::Missing, None),
    ]
    .into_iter()
    .chain(read_error.then_some(("i-readerr", IntegrityStatus::Missing, None)))
    .collect();
    let names: Vec<&str> = expected.iter().map(|(name, ..)| *name).collect();
    let manifest = AssetIntegrity {
        manifest_version: 1,
        algorithm: "sha256".into(),
        scope: IntegrityScope {
            trees: Vec::new(),
            root_files: names.iter().map(|name| name.to_string()).collect(),
        },
        trees: Vec::new(),
        root_files: names
            .iter()
            .map(|name| IntegrityFile {
                path: name.to_string(),
                sha256: hash.clone(),
                bytes: content.len() as u64,
            })
            .collect(),
        aggregate_sha256: String::new(),
    };

    let results = within_timeout("verify_integrity", move || {
        integrity::verify_integrity(&manifest, &root)
    })?;
    let observed: Vec<_> = results
        .iter()
        .map(|result| {
            (
                result.path.as_str(),
                result.status.clone(),
                result.actual_hash.clone(),
            )
        })
        .collect();
    assert_eq!(observed, expected);
    Ok(())
}

/// Integrity: a listed file larger than the catalog reader's size cap is still
/// hashed. Padding a tampered file past the cap must not turn its `Fail` into
/// `Missing`, and an intact large file still passes: the legacy rows (R11.3).
pub fn integrity_hashes_listed_files_beyond_the_catalog_size_cap() -> TestResult {
    use vfa_engine::federation::integrity::{self, IntegrityStatus};
    use vfa_engine::models::{AssetIntegrity, IntegrityFile, IntegrityScope};

    // One byte past the catalog reader's 20 MiB cap, which is crate-private.
    const PAST_CAP: usize = 20 * 1024 * 1024 + 1;

    let temp = tempfile::tempdir()?;
    let mut padded = b"tampered\n".to_vec();
    padded.resize(PAST_CAP, 0);
    std::fs::write(temp.path().join("a-padded"), &padded)?;
    std::fs::write(temp.path().join("b-intact"), &padded)?;
    let padded_hash = sha256_hex(&padded);

    let entry = |path: &str, sha256: String| IntegrityFile {
        path: path.to_string(),
        sha256,
        bytes: PAST_CAP as u64,
    };
    let manifest = AssetIntegrity {
        manifest_version: 1,
        algorithm: "sha256".into(),
        scope: IntegrityScope {
            trees: Vec::new(),
            root_files: vec!["a-padded".into(), "b-intact".into()],
        },
        trees: Vec::new(),
        root_files: vec![
            entry("a-padded", sha256_hex(b"listed asset\n")),
            entry("b-intact", padded_hash.clone()),
        ],
        aggregate_sha256: String::new(),
    };

    let observed: Vec<_> = integrity::verify_integrity(&manifest, temp.path())
        .into_iter()
        .map(|result| (result.path, result.status, result.actual_hash))
        .collect();
    let expected = [
        ("a-padded", IntegrityStatus::Fail),
        ("b-intact", IntegrityStatus::Pass),
    ]
    .map(|(path, status)| (path.to_string(), status, Some(padded_hash.clone())));
    assert_eq!(observed, expected);
    Ok(())
}

/// Raw `fcntl(2)` and `signal(2)`, declared here so that the shared case needs
/// no crate the Desktop test crate lacks. The values are the generic Linux
/// ones, which x86_64 and aarch64 use.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
mod lease {
    use std::os::fd::AsRawFd as _;

    const F_SETLEASE: i32 = 1024;
    pub const F_WRLCK: i32 = 1;
    pub const F_UNLCK: i32 = 2;
    const SIGIO: i32 = 29;
    const SIG_IGN: usize = 1;

    unsafe extern "C" {
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
        fn signal(signum: i32, handler: usize) -> usize;
    }

    /// Keeps the notice of a lease break, `SIGIO`, from ending the process.
    pub fn ignore_break_notices() {
        // SAFETY: `SIG_IGN` installs no handler and touches no memory; it only
        // replaces the default action, which would end the process.
        unsafe { signal(SIGIO, SIG_IGN) };
    }

    /// Sets the lease held through `file` to `kind`.
    pub fn set(file: &std::fs::File, kind: i32) -> std::io::Result<()> {
        // SAFETY: the descriptor stays open while `file` is borrowed, and
        // `F_SETLEASE` takes an `int` argument.
        if unsafe { fcntl(file.as_raw_fd(), F_SETLEASE, kind) } == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    }
}

/// Integrity on Linux: a listed regular file whose open a lease still holds
/// off when the shared open's retries end is `fail` with a null hash, exit 1,
/// and the report counts it unreadable, so integrity quality is `UNAVAILABLE`,
/// not `CURRENT`. A second thread holds a write lease on the file and takes a
/// fresh one every 10 s, so no break that an open starts reaches the kernel's
/// default `lease-break-time` (45 s), at which the kernel downgrades or
/// removes the lease and lets the open through. The case so needs a
/// `fs.lease-break-time` above 10 s and a temporary directory whose filesystem
/// supports leases; elsewhere it fails, never passes. An open that slips in
/// between giving one lease up and taking the next fails the case, at the
/// retake or at the last assertion; it cannot make it pass. The shared open
/// retries for 46 s, so this case takes about 47 s.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub fn integrity_report_fails_closed_on_a_file_a_lease_holds_off(
    fixture_root: &Path,
) -> TestResult {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};
    use vfa_engine::headless::{
        ReportInputStatus, ReportProducer, ReportRequest, ReportResult, ReportService,
    };
    use vfa_engine::models::report::{OutputFormat, ReportType};

    let temp = tempfile::tempdir()?;
    let root = temp.path().to_path_buf();
    copy_catalog(fixture_root, &root)?;
    let content = b"listed asset\n";
    let listed = root.join("README.md");
    std::fs::write(&listed, content)?;
    let manifest = json!({
        "manifest_version": 1,
        "algorithm": "sha256",
        "scope": {"trees": [], "root_files": ["README.md"]},
        "trees": [],
        "root_files": [
            {"path": "README.md", "sha256": sha256_hex(content), "bytes": content.len()}
        ],
        "aggregate_sha256": "0",
    });
    std::fs::write(
        root.join("catalog").join("asset-integrity.json"),
        serde_json::to_vec(&manifest)?,
    )?;
    std::fs::write(root.join("registry.toml"), "")?;
    let request = ReportRequest {
        catalog_root: root.clone(),
        registry_path: root.join("registry.toml"),
        policy_path: root.join("policy.toml"),
        index_path: root.join("index.db"),
        report_types: vec![ReportType::Integrity],
        format: OutputFormat::Json,
        workspace_filter: None,
        allow_empty_policy: true,
        producer: ReportProducer {
            name: "engine-cases".into(),
            version: "0".into(),
        },
    };
    let observe = |report: &ReportResult| {
        let data = &report.payload["data"];
        (
            report.exit_code,
            data["pass_count"].clone(),
            data["fail_count"].clone(),
            data["results"][0].get("actual_hash").cloned(),
            report.quality.integrity,
        )
    };

    // Without the lease the row passes, so only the lease changes it below.
    let hash = Some(json!(sha256_hex(content)));
    assert_eq!(
        observe(&ReportService::generate(&request)),
        (0, json!(1), json!(0), hash, ReportInputStatus::Current)
    );

    lease::ignore_break_notices();
    let holder = std::fs::File::open(&listed)?;
    lease::set(&holder, lease::F_WRLCK).map_err(|e| format!("take the first lease: {e}"))?;
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let keeper = std::thread::spawn({
        let stop = std::sync::Arc::clone(&stop);
        move || -> Result<(), String> {
            let mut taken = Instant::now();
            while !stop.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(50));
                if taken.elapsed() >= Duration::from_secs(10) {
                    lease::set(&holder, lease::F_UNLCK).map_err(|e| format!("give up: {e}"))?;
                    lease::set(&holder, lease::F_WRLCK).map_err(|e| format!("take: {e}"))?;
                    taken = Instant::now();
                }
            }
            lease::set(&holder, lease::F_UNLCK).map_err(|e| format!("release: {e}"))
        }
    });
    let leased = within_bound(
        Duration::from_secs(90),
        "still held off",
        "ReportService::generate under a lease",
        move || ReportService::generate(&request),
    );
    stop.store(true, Ordering::SeqCst);
    let kept = keeper.join().map_err(|_| "the lease holder panicked")?;
    kept.map_err(|error| format!("the lease was not held throughout: {error}"))?;
    assert_eq!(
        observe(&leased?),
        (
            1,
            json!(0),
            json!(1),
            Some(Value::Null),
            ReportInputStatus::Unavailable
        )
    );
    Ok(())
}

#[cfg(unix)]
const VALID_REGISTRY: &str =
    "[[workspace]]\npath = \"/tmp/vfa-special-file-case\"\nname = \"special\"\n";

#[cfg(unix)]
type RegistryLoad = Result<vfa_engine::federation::registry::LoadResult, TuiError>;

#[cfg(unix)]
fn load_registry(path: &Path) -> Result<RegistryLoad, Box<dyn Error>> {
    let path = path.to_path_buf();
    within_timeout("WorkspaceRegistry::load", move || {
        vfa_engine::federation::registry::WorkspaceRegistry::load(&path)
    })
}

/// Registry: absent (also under a parent that is a file) stays `NotFound`; a
/// FIFO, a directory or invalid UTF-8 is a `RegistryParse` error; a symlink to
/// a valid registry loads; `reload` of a file replaced by a FIFO fails without
/// blocking and keeps the last good entries (Req 6.2, 6.5).
#[cfg(unix)]
pub fn registry_load_and_reload_refuse_special_files_without_blocking() -> TestResult {
    use vfa_engine::federation::registry::LoadResult;

    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    std::fs::write(dir.join("plain"), b"a file, not a directory")?;

    for absent in [
        dir.join("absent.toml"),
        dir.join("plain").join("child.toml"),
    ] {
        match load_registry(&absent)? {
            Ok(LoadResult::NotFound(registry)) => assert!(registry.entries.is_empty()),
            other => panic!("{}: expected NotFound, got {other:?}", absent.display()),
        }
    }

    let fifo = dir.join("fifo.toml");
    make_fifo(&fifo)?;
    match load_registry(&fifo)? {
        Err(TuiError::RegistryParse { detail, .. }) => {
            assert!(detail.contains("not a regular file"), "{detail}")
        }
        other => panic!("FIFO registry: expected RegistryParse, got {other:?}"),
    }

    let directory = dir.join("directory.toml");
    std::fs::create_dir(&directory)?;
    match load_registry(&directory)? {
        Err(TuiError::RegistryParse { .. }) => {}
        other => panic!("directory registry: expected RegistryParse, got {other:?}"),
    }

    let target = dir.join("target.toml");
    std::fs::write(&target, VALID_REGISTRY)?;
    let link = dir.join("link.toml");
    std::os::unix::fs::symlink(&target, &link)?;
    let mut registry = match load_registry(&link)? {
        Ok(LoadResult::Loaded(registry)) => registry,
        other => panic!("symlinked registry: expected Loaded, got {other:?}"),
    };
    assert_eq!(registry.entries.len(), 1);
    assert_eq!(registry.entries[0].name.as_deref(), Some("special"));

    let invalid = dir.join("invalid.toml");
    std::fs::write(&invalid, b"name = \"\xff\xfe\"\n")?;
    match load_registry(&invalid)? {
        Err(TuiError::RegistryParse { detail, .. }) => {
            assert_eq!(detail, "stream did not contain valid UTF-8")
        }
        other => panic!("invalid UTF-8 registry: expected RegistryParse, got {other:?}"),
    }

    // Replace the loaded registry's file with a FIFO, then reload.
    std::fs::remove_file(&link)?;
    make_fifo(&link)?;
    let (registry, reloaded) = within_timeout("WorkspaceRegistry::reload", move || {
        let reloaded = registry.reload();
        (registry, reloaded)
    })?;
    match reloaded {
        Err(TuiError::RegistryParse { .. }) => {}
        other => panic!("FIFO reload: expected RegistryParse, got {other:?}"),
    }
    assert_eq!(
        registry.entries.len(),
        1,
        "reload must retain the last good entries"
    );
    assert_eq!(registry.entries[0].name.as_deref(), Some("special"));
    Ok(())
}

#[cfg(unix)]
type PolicyLoad = Result<vfa_engine::policy::parser::PolicyConfig, TuiError>;

#[cfg(unix)]
fn load_policies(path: &Path) -> Result<PolicyLoad, Box<dyn Error>> {
    let path = path.to_path_buf();
    within_timeout("policy::parser::load", move || {
        vfa_engine::policy::parser::load(&path)
    })
}

/// Policies: absent (also under a parent that is a file) stays "no policies
/// file"; a FIFO, a directory or invalid UTF-8 is a `PolicyParse` error; a
/// symlink to a valid policies file loads its rules.
#[cfg(unix)]
pub fn policy_load_refuses_special_files_without_blocking() -> TestResult {
    let temp = tempfile::tempdir()?;
    let dir = temp.path();
    std::fs::write(dir.join("plain"), b"a file, not a directory")?;

    for absent in [
        dir.join("absent.toml"),
        dir.join("plain").join("child.toml"),
    ] {
        match load_policies(&absent)? {
            Ok(config) => {
                assert!(config.no_policies_file, "{}", absent.display());
                assert!(config.rules.is_empty());
            }
            Err(error) => panic!("{}: expected Ok, got {error:?}", absent.display()),
        }
    }

    let fifo = dir.join("fifo.toml");
    make_fifo(&fifo)?;
    match load_policies(&fifo)? {
        Err(TuiError::PolicyParse { detail, .. }) => {
            assert!(detail.contains("not a regular file"), "{detail}")
        }
        other => panic!("FIFO policies: expected PolicyParse, got {other:?}"),
    }

    let invalid = dir.join("invalid.toml");
    std::fs::write(&invalid, b"# \xff\xfe\n")?;
    match load_policies(&invalid)? {
        Err(TuiError::PolicyParse { detail, .. }) => {
            assert_eq!(detail, "stream did not contain valid UTF-8")
        }
        other => panic!("invalid UTF-8 policies: expected PolicyParse, got {other:?}"),
    }

    let directory = dir.join("directory.toml");
    std::fs::create_dir(&directory)?;
    match load_policies(&directory)? {
        Err(TuiError::PolicyParse { .. }) => {}
        other => panic!("directory policies: expected PolicyParse, got {other:?}"),
    }

    let target = dir.join("target.toml");
    std::fs::write(
        &target,
        "[[rule]]\nid = \"require-scanner\"\ntype = \"require_asset\"\n\
         asset_id = \"aws-iam-analyzer\"\nseverity = \"critical\"\nscope = \"all\"\n\
         description = \"Need scanner\"\n",
    )?;
    let link = dir.join("link.toml");
    std::os::unix::fs::symlink(&target, &link)?;
    match load_policies(&link)? {
        Ok(config) => {
            assert!(!config.no_policies_file);
            assert!(config.parse_errors.is_empty(), "{:?}", config.parse_errors);
            let ids: Vec<_> = config.rules.iter().map(|rule| rule.id.as_str()).collect();
            assert_eq!(ids, ["require-scanner"]);
        }
        Err(error) => panic!("symlinked policies: expected Ok, got {error:?}"),
    }
    Ok(())
}
