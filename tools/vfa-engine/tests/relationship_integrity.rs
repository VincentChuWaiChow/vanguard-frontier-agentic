//! Synthetic engine-only checks; no native frontend or cross-platform proof.
//! Source identity and safe integrity reads exist only on Unix and Windows.
#![cfg(any(unix, windows))]
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use vfa_engine::engine::findings::{
    dependency_findings, integrity_findings, FileStatus, FindingsQuality,
};
use vfa_engine::engine::session::SourceSession;
use vfa_engine::engine::snapshot::CollectionKind;

const HELLO: &str = "b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9";
fn copy_tree(source: &Path, target: &Path) {
    fs::create_dir_all(target).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), target.join(entry.file_name())).unwrap();
        }
    }
}
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("synthetic source Ω");
    copy_tree(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/compatibility/core"),
        &root,
    );
    fs::write(
        root.join("package.json"),
        r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
    )
    .unwrap();
    (temp, root)
}
fn write_json(root: &Path, name: &str, value: Value) {
    fs::write(root.join("catalog").join(name), value.to_string()).unwrap();
}
fn manifest(root: &Path, paths: &[&str]) {
    // As the generator does: a root file is one component; a deeper path is
    // listed under the tree named by its first component.
    let entry = |p: &str| json!({"path":p,"sha256":HELLO,"bytes":11});
    let (nested, roots): (Vec<&str>, Vec<&str>) = paths.iter().partition(|p| p.contains('/'));
    let mut trees = std::collections::BTreeMap::<&str, Vec<Value>>::new();
    for p in nested {
        trees
            .entry(p.split('/').next().unwrap())
            .or_default()
            .push(entry(p));
    }
    write_json(
        root,
        "asset-integrity.json",
        json!({"manifest_version":1,"algorithm":"sha256","scope":{"trees":trees.keys().collect::<Vec<_>>(),"root_files":roots},"trees":trees.iter().map(|(t, f)| json!({"tree":t,"aggregate_sha256":"0".repeat(64),"files":f})).collect::<Vec<_>>(),"root_files":roots.iter().map(|p| entry(p)).collect::<Vec<_>>(),"aggregate_sha256":"0".repeat(64)}),
    );
}
fn snapshot(root: &Path) -> std::sync::Arc<vfa_engine::engine::snapshot::CatalogSnapshot> {
    SourceSession::new().select(root).unwrap()
}

#[test]
fn exact_graph_provenance_and_traversal_are_snapshot_bound() {
    let (_temp, root) = fixture();
    let snapshot = snapshot(&root);
    let findings = dependency_findings(&snapshot);
    assert_eq!(findings.quality, FindingsQuality::Current);
    assert_eq!(findings.context, *snapshot.context());
    assert_eq!(findings.inputs.len(), 5);
    for input in &findings.inputs {
        assert_eq!(
            input.sha256.as_deref(),
            snapshot.catalog().content_hash_for(&input.path)
        );
    }
    let graph = findings.graph.as_ref().unwrap();
    let edges: Vec<_> = graph
        .edges
        .iter()
        .map(|e| (e.from.as_str(), e.to.as_str(), format!("{:?}", e.edge_type)))
        .collect();
    assert_eq!(
        edges,
        vec![
            ("alpha-agent", "codex-rule", "Configures".into()),
            ("alpha-agent", "identity-mcp", "References".into()),
            ("alpha-agent", "identity-skill", "DependsOn".into()),
            ("reviewer", "alpha-agent", "Contains".into()),
            ("reviewer", "zeta-agent", "Contains".into())
        ]
    );
    assert!(findings.cycles.is_empty());
    assert_eq!(
        findings.node_ids,
        vec![
            "Beta-agent",
            "alpha-agent",
            "codex-rule",
            "identity-mcp",
            "identity-skill",
            "reviewer",
            "zeta-agent"
        ]
    );
    assert_eq!(
        graph.blast_radius("identity-skill").dependents,
        vec!["alpha-agent", "reviewer"]
    );
    assert_eq!(
        findings
            .assets
            .iter()
            .map(|a| (a.id.as_str(), a.collection, a.path.as_str()))
            .collect::<Vec<_>>(),
        vec![
            ("Beta-agent", CollectionKind::Agents, "agents/beta/"),
            ("alpha-agent", CollectionKind::Agents, "agents/alpha/"),
            ("codex-rule", CollectionKind::Rules, "rules/codex/"),
            (
                "identity-mcp",
                CollectionKind::McpReferences,
                "mcp/identity/"
            ),
            ("identity-skill", CollectionKind::Skills, "skills/identity/"),
            (
                "reviewer",
                CollectionKind::Roles,
                "catalog/install-roles.json"
            ),
            ("zeta-agent", CollectionKind::Agents, "agents/zeta/"),
        ]
    );
    fs::write(root.join("catalog/agents.json"), b"[]").unwrap();
    let retained = dependency_findings(&snapshot);
    assert_eq!(retained.graph.as_ref().unwrap().edges.len(), 5);
    assert_eq!(retained.inputs, findings.inputs);
}
#[test]
fn collision_blocks_untyped_graph_before_identity_overwrite() {
    let (_temp, root) = fixture();
    let mut agents: Value =
        serde_json::from_slice(&fs::read(root.join("catalog/agents.json")).unwrap()).unwrap();
    agents[2]["id"] = json!("identity-skill");
    write_json(&root, "agents.json", agents);
    let findings = dependency_findings(&snapshot(&root));
    assert_eq!(findings.quality, FindingsQuality::Partial);
    assert!(findings.graph.is_none());
    assert_eq!(findings.collisions.len(), 1);
    assert_eq!(findings.collisions[0].id, "identity-skill");
    assert_eq!(findings.collisions[0].collections.len(), 2);
    assert_eq!(
        findings
            .unresolved
            .iter()
            .map(|r| r.to.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha-agent"]
    );
}
#[test]
fn unresolved_reference_and_missing_input_are_not_healthy_zero() {
    let (_temp, root) = fixture();
    fs::remove_file(root.join("catalog/skills.json")).unwrap();
    let findings = dependency_findings(&snapshot(&root));
    assert_eq!(findings.quality, FindingsQuality::Partial);
    assert_eq!(findings.unresolved.len(), 1);
    assert_eq!(findings.unresolved[0].to, "identity-skill");
    assert!(findings.inputs.iter().any(|i| !i.issues.is_empty()));
}
#[test]
fn shared_cycle_algorithm_and_stable_results() {
    let (_temp, root) = fixture();
    let mut roles: Value =
        serde_json::from_slice(&fs::read(root.join("catalog/install-roles.json")).unwrap())
            .unwrap();
    roles["roles"]["reviewer"]["agents"] = json!(["reviewer"]);
    write_json(&root, "install-roles.json", roles);
    let snap = snapshot(&root);
    let findings = dependency_findings(&snap);
    assert_eq!(findings.cycles, vec![vec!["reviewer".to_string()]]);
    assert_eq!(findings.unresolved.len(), 1); // typed role target is not an agent
    assert_eq!(findings.cycles, dependency_findings(&snap).cycles);
}
#[test]
fn matched_mismatched_missing_and_captured_manifest_hash() {
    let (_temp, root) = fixture();
    manifest(&root, &["z-missing", "b-mismatch", "a-match"]);
    fs::write(root.join("a-match"), b"hello world").unwrap();
    fs::write(root.join("b-mismatch"), b"changed").unwrap();
    let snap = snapshot(&root);
    let findings = integrity_findings(&snap, 1024);
    assert_eq!(findings.quality, FindingsQuality::Current);
    assert_eq!(
        findings
            .files
            .iter()
            .map(|f| (&*f.path, &f.status))
            .collect::<Vec<_>>(),
        vec![
            ("a-match", &FileStatus::Pass),
            ("b-mismatch", &FileStatus::Fail),
            ("z-missing", &FileStatus::Missing)
        ]
    );
    assert_eq!(findings.files[0].actual_hash.as_deref(), Some(HELLO));
    assert_eq!(findings.files[0].expected_hash, HELLO);
    assert_eq!(findings.context, *snap.context());
    let manifest_input = &findings.inputs[0];
    assert_eq!(
        manifest_input.sha256.as_deref(),
        snap.catalog().content_hash_for(&manifest_input.path)
    );
    fs::write(root.join("catalog/asset-integrity.json"), b"not json").unwrap();
    assert_eq!(integrity_findings(&snap, 1024).inputs, findings.inputs);
}
#[test]
fn missing_malformed_unsupported_and_incomplete_manifests_are_unavailable() {
    for mode in 0..8 {
        let (_temp, root) = fixture();
        manifest(&root, &["file"]);
        let path = root.join("catalog/asset-integrity.json");
        match mode {
            0 => fs::remove_file(&path).unwrap(),
            1 => fs::write(&path, b"not json").unwrap(),
            _ => {
                let mut value: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
                match mode {
                    2 => value["algorithm"] = json!("sha512"),
                    3 => value["manifest_version"] = json!(2),
                    4 => value["root_files"] = json!([]),
                    // A root-file entry is one component; a tree entry lies inside its tree.
                    6 => {
                        value["scope"]["root_files"] = json!(["catalog/agents.json"]);
                        value["root_files"][0]["path"] = json!("catalog/agents.json");
                    }
                    7 => {
                        let entry = value["root_files"][0].take();
                        value["scope"] = json!({"trees":["agents"],"root_files":[]});
                        value["root_files"] = json!([]);
                        value["trees"] = json!([{"tree":"agents","aggregate_sha256":"0".repeat(64),"files":[entry]}]);
                    }
                    _ => value["root_files"][0]["sha256"] = json!("invalid"),
                };
                write_json(&root, "asset-integrity.json", value);
            }
        }
        let findings = integrity_findings(&snapshot(&root), 1024);
        assert_eq!(
            findings.quality,
            FindingsQuality::Unavailable,
            "mode {mode}"
        );
        assert!(!findings.issues.is_empty());
        assert!(findings.files.is_empty());
    }
}
#[test]
fn traversal_absolute_drive_backslash_and_ambiguous_paths_are_rejected() {
    let (temp, root) = fixture();
    fs::write(temp.path().join("outside"), b"hello world").unwrap();
    let absolute = temp.path().join("outside").to_str().unwrap().to_string();
    let paths = [
        "../outside",
        absolute.as_str(),
        "C:/outside",
        "a\\b",
        "a//b",
        "./outside",
        "a/../outside",
    ];
    manifest(&root, &paths);
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(findings.quality, FindingsQuality::Partial);
    assert_eq!(findings.files.len(), paths.len());
    for file in findings.files {
        assert_eq!(file.status, FileStatus::Unavailable);
        assert!(file.actual_hash.is_none());
        assert!(file.issue.is_some());
    }
}
#[cfg(unix)]
#[test]
fn symlinks_parent_symlinks_directories_and_fifo_fail_closed_without_blocking() {
    use std::os::unix::fs::symlink;
    let (temp, root) = fixture();
    let outside = temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("file"), b"hello world").unwrap();
    symlink(outside.join("file"), root.join("leaf")).unwrap();
    symlink(&outside, root.join("parent")).unwrap();
    fs::create_dir(root.join("directory")).unwrap();
    let fifo = std::ffi::CString::new(root.join("fifo").as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: CString is NUL terminated and valid through this call; mode has no memory effects.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    manifest(&root, &["leaf", "parent/file", "directory", "fifo"]);
    let findings = integrity_findings(&snapshot(&root), 1024);
    for file in findings.files {
        assert_eq!(file.status, FileStatus::Unavailable, "{}", file.path);
        assert!(file.actual_hash.is_none());
    }
}
#[test]
fn oversized_files_do_not_return_truncated_success() {
    let (_temp, root) = fixture();
    manifest(&root, &["large"]);
    fs::write(root.join("large"), b"hello world").unwrap();
    let findings = integrity_findings(&snapshot(&root), 10);
    assert_eq!(findings.files[0].status, FileStatus::Unavailable);
    assert!(findings.files[0].actual_hash.is_none());
}

#[test]
fn hard_byte_ceiling_applies_even_when_caller_requests_unlimited() {
    let (_temp, root) = fixture();
    manifest(&root, &["sparse-large"]);
    fs::File::create(root.join("sparse-large"))
        .unwrap()
        .set_len(vfa_engine::engine::findings::MAX_INTEGRITY_FILE_BYTES + 1)
        .unwrap();
    let findings = integrity_findings(&snapshot(&root), u64::MAX);
    assert_eq!(findings.files[0].status, FileStatus::Unavailable);
    assert!(findings.files[0].actual_hash.is_none());
}

#[test]
fn incomplete_dependency_inputs_retain_exact_named_subset() {
    let (_temp, root) = fixture();
    let mut agents: Value =
        serde_json::from_slice(&fs::read(root.join("catalog/agents.json")).unwrap()).unwrap();
    let mut tainted = agents[0].clone();
    tainted["id"] = json!("tainted-agent");
    tainted["summary"] = json!("synthetic\u{0001}control");
    agents.as_array_mut().unwrap().push(tainted);
    write_json(&root, "agents.json", agents);
    let findings = dependency_findings(&snapshot(&root));
    assert_eq!(findings.quality, FindingsQuality::Partial);
    assert_eq!(findings.graph.as_ref().unwrap().edges.len(), 5);
    assert!(findings.inputs.iter().any(|i| i.collection
        == vfa_engine::engine::snapshot::CollectionKind::Agents
        && i.status == vfa_engine::engine::snapshot::CollectionStatus::Partial
        && !i.issues.is_empty()));
    for name in [
        "agents.json",
        "skills.json",
        "install-roles.json",
        "mcp-references.json",
        "rules.json",
    ] {
        fs::remove_file(root.join("catalog").join(name)).unwrap();
    }
    let unavailable = dependency_findings(&snapshot(&root));
    assert_eq!(unavailable.quality, FindingsQuality::Unavailable);
    assert!(unavailable
        .inputs
        .iter()
        .all(|i| !i.issues.is_empty() && i.sha256.is_none()));
}

#[test]
fn non_directory_parent_is_unavailable_not_missing() {
    let (_temp, root) = fixture();
    manifest(&root, &["parent/file"]);
    fs::write(root.join("parent"), b"synthetic").unwrap();
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(findings.files[0].status, FileStatus::Unavailable);
    assert!(findings.files[0].actual_hash.is_none());
}
#[test]
fn name_that_the_system_does_not_allow_is_unavailable_not_missing() {
    let (_temp, root) = fixture();
    // Unix allows nearly every character, but not this many.
    let name = if cfg!(windows) {
        "a<b".to_owned()
    } else {
        "x".repeat(300)
    };
    manifest(&root, &[&name]);
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(findings.files[0].status, FileStatus::Unavailable);
    assert_eq!(
        findings.files[0].issue.as_deref(),
        Some("File access unavailable: InvalidFilename")
    );
}
#[test]
fn root_replacement_never_rebinds_snapshot() {
    let (temp, root) = fixture();
    manifest(&root, &["file"]);
    fs::write(root.join("file"), b"hello world").unwrap();
    let snap = snapshot(&root);
    fs::rename(&root, temp.path().join("retained")).unwrap();
    copy_tree(&temp.path().join("retained"), &root);
    let findings = integrity_findings(&snap, 1024);
    assert_eq!(findings.quality, FindingsQuality::Unavailable);
    assert!(findings.files.iter().all(|f| f.actual_hash.is_none()));
    assert!(!findings.issues.is_empty());
}
#[cfg(unix)]
#[test]
fn replacement_by_symlink_after_snapshot_cannot_read_outside() {
    use std::os::unix::fs::symlink;
    let (temp, root) = fixture();
    manifest(&root, &["file"]);
    fs::write(root.join("file"), b"hello world").unwrap();
    let snap = snapshot(&root);
    fs::write(temp.path().join("synthetic"), b"hello world").unwrap();
    fs::remove_file(root.join("file")).unwrap();
    symlink(temp.path().join("synthetic"), root.join("file")).unwrap();
    assert_eq!(
        integrity_findings(&snap, 1024).files[0].status,
        FileStatus::Unavailable
    );
}

#[test]
fn repeated_catalog_reference_yields_one_edge_and_unresolved_stays_a_finding() {
    let (_temp, root) = fixture();
    let mut agents: Value =
        serde_json::from_slice(&fs::read(root.join("catalog/agents.json")).unwrap()).unwrap();
    agents[2]["companion_skills"] = json!(["identity-skill", "identity-skill", "nope"]);
    write_json(&root, "agents.json", agents);
    let findings = dependency_findings(&snapshot(&root));
    let edges = &findings.graph.as_ref().unwrap().edges;
    let mut unique = edges
        .iter()
        .map(|e| (e.from.as_str(), e.to.as_str(), format!("{:?}", e.edge_type)))
        .collect::<Vec<_>>();
    unique.dedup();
    assert_eq!(unique.len(), edges.len(), "{unique:?}");
    assert_eq!(findings.unresolved.len(), 1);
    // Every input is fully observed: an unresolved reference is a finding,
    // not an incomplete observation.
    assert!(findings.inputs.iter().all(|i| i.issues.is_empty()));
    assert_eq!(findings.quality, FindingsQuality::Current);
}
// The search-only parent open (O_PATH) exists only on Linux and Android; other
// Unix targets still need read permission on a parent directory.
#[cfg(any(target_os = "linux", target_os = "android"))]
#[test]
fn search_only_parent_directory_is_traversed_like_path_resolution() {
    use std::os::unix::fs::PermissionsExt;
    let (_temp, root) = fixture();
    manifest(&root, &["sub/file"]);
    fs::create_dir(root.join("sub")).unwrap();
    fs::write(root.join("sub/file"), b"hello world").unwrap();
    let snap = snapshot(&root);
    // Search without read permission. Root bypasses this check, so the test only
    // discriminates without CAP_DAC_OVERRIDE/CAP_DAC_READ_SEARCH.
    fs::set_permissions(root.join("sub"), fs::Permissions::from_mode(0o311)).unwrap();
    let by_path = fs::read(root.join("sub/file")).map(|b| b.len());
    let findings = integrity_findings(&snap, 1024);
    fs::set_permissions(root.join("sub"), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(by_path.unwrap(), 11);
    assert_eq!(
        findings.files[0].status,
        FileStatus::Pass,
        "{:?}",
        findings.files[0].issue
    );
    assert_eq!(findings.quality, FindingsQuality::Current);
}
#[cfg(target_os = "linux")]
#[test]
fn tty_at_manifest_path_never_becomes_controlling_terminal() {
    const CHILD: &str = "VFA_FINDINGS_CTTY_CHILD";
    const NAME: &str = "tty_at_manifest_path_never_becomes_controlling_terminal";
    if std::env::var_os(CHILD).is_none() {
        // A session leader is needed, so run in a child process of this binary.
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--nocapture", "--test-threads=1"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned()
            + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
        return;
    }
    let null = std::ptr::null::<libc::c_char>();
    // SAFETY: plain syscalls with NUL-terminated literals or null pointers.
    unsafe {
        assert!(libc::setsid() > 0);
        if libc::unshare(libc::CLONE_NEWNS) != 0 {
            eprintln!("skipped: a private mount namespace needs CAP_SYS_ADMIN");
            return;
        }
        let flags = libc::MS_REC | libc::MS_PRIVATE;
        if libc::mount(null, c"/".as_ptr(), null, flags, std::ptr::null()) != 0 {
            // EINVAL where "/" is not a mount point (a chroot): without private
            // propagation the bind mount below could leak, so do not proceed.
            eprintln!("skipped: cannot make the mount namespace private");
            return;
        }
    }
    // SAFETY: the returned descriptor stays open until process exit; the name
    // buffer outlives the call and its length is passed.
    let mut pts = [0 as libc::c_char; 128];
    unsafe {
        let master = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(master >= 0);
        assert_eq!(libc::grantpt(master), 0);
        assert_eq!(libc::unlockpt(master), 0);
        assert_eq!(libc::ptsname_r(master, pts.as_mut_ptr(), pts.len()), 0);
    }
    let (_temp, root) = fixture();
    manifest(&root, &["tty"]);
    fs::write(root.join("tty"), b"").unwrap();
    let node = std::ffi::CString::new(root.join("tty").as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: NUL-terminated paths; the bind mount lives in this private namespace.
    let bind = unsafe {
        libc::mount(
            pts.as_ptr(),
            node.as_ptr(),
            null,
            libc::MS_BIND,
            std::ptr::null(),
        )
    };
    assert_eq!(bind, 0);
    let has_ctty = || {
        // SAFETY: NUL-terminated literal; a returned descriptor is closed at once.
        let fd = unsafe { libc::open(c"/dev/tty".as_ptr(), libc::O_RDONLY | libc::O_NOCTTY) };
        if fd >= 0 {
            unsafe { libc::close(fd) };
        }
        fd >= 0
    };
    assert!(!has_ctty());
    let findings = integrity_findings(&snapshot(&root), 1024);
    let acquired = has_ctty();
    // SAFETY: NUL-terminated path of the bind mount made above.
    unsafe { libc::umount2(node.as_ptr(), libc::MNT_DETACH) };
    assert!(
        !acquired,
        "opening a listed tty made it the controlling terminal"
    );
    assert_eq!(findings.files[0].status, FileStatus::Unavailable);
}

/// A directory junction made by `cmd /c mklink /J`, which needs no privilege.
#[cfg(windows)]
fn junction(link: &Path, target: &Path) {
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap();
    assert!(made.status.success(), "{made:?}");
}
#[cfg(windows)]
#[test]
fn windows_junction_in_a_manifest_path_is_refused_not_followed() {
    let (temp, root) = fixture();
    let outside = temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("file"), b"hello world").unwrap();
    junction(&root.join("linked"), &outside);
    // As an intermediate directory and as the listed entry itself.
    manifest(&root, &["linked/file", "linked"]);
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(findings.quality, FindingsQuality::Partial);
    assert_eq!(findings.files.len(), 2);
    for file in &findings.files {
        assert_eq!(file.status, FileStatus::Unavailable, "{}", file.path);
        assert!(file.actual_hash.is_none(), "{}", file.path);
        assert!(file.actual_bytes.is_none(), "{}", file.path);
    }
    let by_path = |p: &str| findings.files.iter().find(|f| f.path == p).unwrap();
    assert_eq!(
        by_path("linked/file").issue.as_deref(),
        Some("Manifest path component is a reparse point")
    );
    // The outside file is reachable by path through the junction, so a
    // followed open would have hashed it as a Pass.
    assert_eq!(fs::read(root.join("linked/file")).unwrap(), b"hello world");
}
#[cfg(windows)]
#[test]
fn windows_directory_entry_and_file_parent_are_unavailable_not_missing() {
    let (_temp, root) = fixture();
    fs::create_dir(root.join("directory")).unwrap();
    fs::write(root.join("parent"), b"synthetic").unwrap();
    manifest(&root, &["directory", "parent/file"]);
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(findings.quality, FindingsQuality::Partial);
    for file in &findings.files {
        assert_eq!(file.status, FileStatus::Unavailable, "{}", file.path);
        assert!(file.actual_hash.is_none(), "{}", file.path);
        assert!(file.issue.is_some(), "{}", file.path);
    }
}
#[cfg(windows)]
#[test]
fn windows_file_symlink_at_a_listed_path_is_refused() {
    let (temp, root) = fixture();
    fs::write(temp.path().join("synthetic"), b"hello world").unwrap();
    manifest(&root, &["leaf"]);
    match std::os::windows::fs::symlink_file(temp.path().join("synthetic"), root.join("leaf")) {
        Ok(()) => {}
        // ERROR_PRIVILEGE_NOT_HELD: no symlink privilege or Developer Mode.
        Err(error) if error.raw_os_error() == Some(1314) => {
            println!(
                "SKIP windows_file_symlink_at_a_listed_path_is_refused: no symlink privilege \
                 (os error 1314); file symlink refusal not exercised"
            );
            return;
        }
        Err(error) => panic!("cannot create the symlink: {error}"),
    }
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(findings.files[0].status, FileStatus::Unavailable);
    assert!(findings.files[0].actual_hash.is_none());
}
#[cfg(windows)]
#[test]
fn windows_root_replaced_after_snapshot_never_rebinds() {
    // 0: a junction to the original directory itself, whose identity a
    // followed open would match; 1: a junction to a copy; 2: a plain copy.
    for mode in 0..3 {
        let (temp, root) = fixture();
        manifest(&root, &["file"]);
        fs::write(root.join("file"), b"hello world").unwrap();
        let snap = snapshot(&root);
        let retained = temp.path().join("retained");
        fs::rename(&root, &retained).unwrap();
        match mode {
            0 => junction(&root, &retained),
            1 => {
                let copy = temp.path().join("copy");
                copy_tree(&retained, &copy);
                junction(&root, &copy);
            }
            _ => copy_tree(&retained, &root),
        }
        let findings = integrity_findings(&snap, 1024);
        assert_eq!(
            findings.quality,
            FindingsQuality::Unavailable,
            "mode {mode}"
        );
        assert!(
            findings
                .files
                .iter()
                .all(|f| f.status != FileStatus::Pass && f.actual_hash.is_none()),
            "mode {mode}"
        );
        let expected = if mode == 2 {
            "Selected source directory no longer has captured native identity"
        } else {
            "Source directory cannot be safely opened"
        };
        assert_eq!(findings.issues, vec![expected.to_string()], "mode {mode}");
    }
}
#[cfg(windows)]
#[test]
fn windows_manifest_name_differing_only_in_letter_case_is_observed_as_found() {
    // Observed on NTFS with the default case-insensitive setting (and no
    // per-directory case sensitivity): the handle-relative open does not
    // request OBJ_CASE_INSENSITIVE, yet the system-wide object manager setting
    // still makes the lookup case-insensitive, so the listed spelling opens the
    // on-disk file and its content is hashed. On Unix the same manifest
    // reports the entry Missing. Recorded behavior, not a design choice.
    let (_temp, root) = fixture();
    manifest(&root, &["CASE-FILE"]);
    fs::write(root.join("case-file"), b"hello world").unwrap();
    let findings = integrity_findings(&snapshot(&root), 1024);
    assert_eq!(
        findings.files[0].status,
        FileStatus::Pass,
        "{:?}",
        findings.files[0].issue
    );
    assert_eq!(findings.files[0].actual_hash.as_deref(), Some(HELLO));
}
