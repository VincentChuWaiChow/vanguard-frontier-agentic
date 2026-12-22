//! Engine-only freshness and result-ordering contracts.
use std::path::{Path, PathBuf};
use vfa_engine::engine::catalog::{CatalogController, EntityId, SearchQuery};
use vfa_engine::engine::session::{RefreshTrigger, SourceSession};
use vfa_engine::engine::snapshot::{CollectionKind, CollectionStatus};
use vfa_engine::search::fuzzy::SearchEngine;

fn copy(source: &Path, dest: &Path) {
    std::fs::create_dir_all(dest).unwrap();
    for e in std::fs::read_dir(source).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            copy(&e.path(), &dest.join(e.file_name()));
        } else {
            std::fs::copy(e.path(), dest.join(e.file_name())).unwrap();
        }
    }
}
fn fixture() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    // select() canonicalizes the root and keys content hashes by that path, so
    // a symlinked TMPDIR (macOS /var) would make every hash lookup miss.
    let root = std::fs::canonicalize(temp.path()).unwrap().join("Ω 東京");
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/compatibility/core"),
        &root,
    );
    std::fs::write(
        root.join("package.json"),
        r#"{"name":"@raishin/vanguard-frontier-agentic"}"#,
    )
    .unwrap();
    let path = root.join("catalog/asset-integrity.json");
    let mut integrity: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    integrity["root_files"] =
        serde_json::json!([{"path":"README.md","sha256":"fixture","bytes":12}]);
    std::fs::write(path, serde_json::to_vec(&integrity).unwrap()).unwrap();
    (temp, root)
}
static WATCHER_LOG: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// Captures the watcher's debug log and returns its current length. The
/// notify callback runs on its own thread, so the subscriber is process-wide
/// and the log interleaves every watch test running in this binary.
fn watcher_log_start() -> usize {
    static INSTALL: std::sync::Once = std::sync::Once::new();
    INSTALL.call_once(|| {
        struct Capture;
        impl std::io::Write for Capture {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                WATCHER_LOG.lock().unwrap().extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_env_filter(tracing_subscriber::EnvFilter::new(
                "vfa_engine::catalog::watcher=debug",
            ))
            .with_writer(|| Capture)
            .finish();
        tracing::subscriber::set_global_default(subscriber).unwrap();
    });
    WATCHER_LOG.lock().unwrap().len()
}

fn watcher_log_since(start: usize) -> String {
    String::from_utf8_lossy(&WATCHER_LOG.lock().unwrap()[start..]).into_owned()
}

fn query(kind: CollectionKind, text: &str) -> SearchQuery {
    SearchQuery {
        collection: kind,
        text: text.into(),
        provider: None,
        harness: None,
    }
}
#[test]
fn shared_ranking_filters_unicode_and_other_collections() {
    let (_t, root) = fixture();
    let mut session = SourceSession::new();
    session.select(&root).unwrap();
    let mut controller = CatalogController::new();
    let mut shared = SearchEngine::new();
    for text in ["", "a", "café", "東京", "zzzz-no-match"] {
        for provider in [None, Some("aws"), Some("azure")] {
            for harness in [None, Some("codex"), Some("cursor")] {
                let mut q = query(CollectionKind::Agents, text);
                q.provider = provider.map(str::to_owned);
                q.harness = harness.map(str::to_owned);
                let request = controller.request(&session, q).unwrap();
                let result = request.execute();
                let snapshot = session.snapshot().unwrap();
                let expected: Vec<_> = shared
                    .search_agents(text, &snapshot.catalog().agents, provider, harness)
                    .into_iter()
                    .map(|i| snapshot.catalog().agents[i].id.clone())
                    .collect();
                assert_eq!(
                    result
                        .entities()
                        .iter()
                        .map(|e| e.id.clone())
                        .collect::<Vec<_>>(),
                    expected
                );
                assert!(controller.accept(&session, result));
            }
        }
        let request = controller
            .request(&session, query(CollectionKind::Skills, text))
            .unwrap();
        let snapshot = session.snapshot().unwrap();
        let expected: Vec<_> = shared
            .search_skills(text, &snapshot.catalog().skills)
            .into_iter()
            .map(|i| snapshot.catalog().skills[i].id.clone())
            .collect();
        assert_eq!(
            request
                .execute()
                .entities()
                .iter()
                .map(|e| e.id.clone())
                .collect::<Vec<_>>(),
            expected
        );
    }
    for kind in [
        CollectionKind::Roles,
        CollectionKind::McpReferences,
        CollectionKind::Rules,
        CollectionKind::Integrity,
    ] {
        let result = controller
            .request(&session, query(kind, ""))
            .unwrap()
            .execute();
        assert!(!result.entities().is_empty(), "{kind:?}");
        let none = controller
            .request(&session, query(kind, "zzzz-no-match"))
            .unwrap()
            .execute();
        assert!(none.entities().is_empty());
    }
}
#[test]
fn stale_queries_source_and_revision_cannot_publish() {
    let (_t, root) = fixture();
    let (_t2, other) = fixture();
    let mut session = SourceSession::new();
    session.select(&root).unwrap();
    let mut c = CatalogController::new();
    let old = c
        .request(&session, query(CollectionKind::Agents, "Alpha"))
        .unwrap()
        .execute();
    let new = c
        .request(&session, query(CollectionKind::Agents, "Beta"))
        .unwrap()
        .execute();
    assert!(c.accept(&session, new));
    assert!(!c.accept(&session, old));
    assert_eq!(c.visible(&session).unwrap().entities()[0].id, "Beta-agent");
    let old = c
        .request(&session, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    std::fs::write(root.join("catalog/agents.json"), "[]").unwrap();
    session.refresh(RefreshTrigger::Manual).unwrap();
    assert!(!c.accept(&session, old));
    let old = c
        .request(&session, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    session.select(&other).unwrap();
    assert!(!c.accept(&session, old));
    let mut foreign = SourceSession::new();
    foreign.select(&other).unwrap();
    let result = c
        .request(&foreign, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(!c.accept(&session, result));
}
#[test]
fn refresh_retains_failed_collections_independently_and_hashes_captured_bytes() {
    use sha2::{Digest, Sha256};
    let (_t, root) = fixture();
    let mut session = SourceSession::new();
    let original = session.select(&root).unwrap();
    let same = session.refresh(RefreshTrigger::ExternalChange).unwrap();
    assert_eq!(same.revision(), original.revision());
    std::fs::write(root.join("catalog/agents.json"), b"broken").unwrap();
    std::fs::write(root.join("catalog/skills.json"), b"[]").unwrap();
    let refreshed = session.refresh(RefreshTrigger::Manual).unwrap();
    assert_eq!(refreshed.revision(), original.revision() + 1);
    assert_eq!(refreshed.catalog().agents.len(), 3);
    assert!(refreshed.catalog().skills.is_empty());
    assert_eq!(
        refreshed.collection(CollectionKind::Agents).status,
        CollectionStatus::Stale
    );
    assert!(!refreshed
        .collection(CollectionKind::Agents)
        .issues
        .is_empty());
    assert!(!refreshed.is_current_data());
    assert_eq!(
        refreshed
            .catalog()
            .content_hash_for(&root.join("catalog/agents.json")),
        original
            .catalog()
            .content_hash_for(&root.join("catalog/agents.json"))
    );
    assert_eq!(
        refreshed
            .catalog()
            .content_hash_for(&root.join("catalog/skills.json")),
        Some(
            Sha256::digest(b"[]")
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
                .as_str()
        )
    );
    std::fs::remove_file(root.join("catalog/agents.json")).unwrap();
    let missing = session.refresh(RefreshTrigger::ExternalChange).unwrap();
    assert_eq!(missing.revision(), refreshed.revision());
    assert_eq!(
        missing.collection(CollectionKind::Agents).status,
        CollectionStatus::Stale
    );
    std::fs::write(root.join("catalog/agents.json"), "[]").unwrap();
    let recovered = session.refresh(RefreshTrigger::Manual).unwrap();
    assert_eq!(recovered.revision(), missing.revision() + 1);
    assert!(recovered.is_current_data());
    assert_eq!(original.catalog().agents.len(), 3);
}
#[test]
fn stable_selection_clears_on_filter_or_removal_and_cannot_authorize_stale_data() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    let id = EntityId {
        collection: CollectionKind::Agents,
        id: "alpha-agent".into(),
    };
    assert!(c.select(&s, id.clone()));
    assert!(c.selection_is_current(&s));
    let result = c
        .request(&s, query(CollectionKind::Agents, "Beta"))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    assert!(c.selection(&s).is_none());
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    c.accept(&s, result);
    c.select(&s, id);
    std::fs::write(root.join("catalog/agents.json"), "broken").unwrap();
    s.refresh(RefreshTrigger::Manual).unwrap();
    assert!(!c.selection_is_current(&s));
    std::fs::write(root.join("catalog/agents.json"), "[]").unwrap();
    s.refresh(RefreshTrigger::Manual).unwrap();
    c.synchronize(&s);
    assert!(c.selection(&s).is_none());
}

#[test]
fn cleared_selection_stays_cleared_and_keeps_the_visible_result() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    let id = EntityId {
        collection: CollectionKind::Agents,
        id: "alpha-agent".into(),
    };
    assert!(c.select(&s, id.clone()));
    c.clear_selection();
    assert!(c.selection(&s).is_none());
    assert!(!c.selection_is_current(&s));
    assert!(c.visible(&s).is_some_and(|r| r.entities().contains(&id)));
    // A later result that still holds the entity does not bring it back.
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    assert!(c.selection(&s).is_none());
}

#[test]
fn partial_reloads_retain_prior_records_and_freshness_events_reject_pending_results() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let pending = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    let path = root.join("catalog/agents.json");
    let original = std::fs::read(&path).unwrap();
    let mut rows: serde_json::Value = serde_json::from_slice(&original).unwrap();
    rows[0]["summary"] = serde_json::json!("\u{1b}tainted");
    std::fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let stale = s.refresh(RefreshTrigger::ExternalChange).unwrap();
    assert_eq!(stale.revision(), first.revision());
    assert_eq!(stale.catalog().agents.len(), 3);
    assert_eq!(
        stale.collection(CollectionKind::Agents).status,
        CollectionStatus::Stale
    );
    assert!(!c.accept(&s, pending));
    std::fs::write(path, original).unwrap();
    let recovered = s.refresh(RefreshTrigger::Manual).unwrap();
    assert_eq!(recovered.revision(), first.revision());
    assert!(recovered.is_current_data());
    for (path, hash) in &recovered.catalog().content_hashes {
        use sha2::{Digest, Sha256};
        assert_eq!(
            *hash,
            Sha256::digest(std::fs::read(path).unwrap())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
    }
    assert!(recovered.observed_at() >= first.observed_at());
}

#[test]
fn unchanged_refresh_keeps_the_published_snapshot_and_its_results() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    // R4.4/D2: unchanged bytes keep the same generation, so the visible result
    // and a search issued before the refresh both survive it.
    let pending = c
        .request(&s, query(CollectionKind::Agents, "Beta"))
        .unwrap()
        .execute();
    let second = s.refresh(RefreshTrigger::Manual).unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &second));
    assert_eq!(first.revision(), second.revision());
    assert!(c.visible(&s).is_some());
    assert!(c.accept(&s, pending));
    assert_eq!(c.visible(&s).unwrap().entities()[0].id, "Beta-agent");
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    let id = EntityId {
        collection: CollectionKind::Agents,
        id: "alpha-agent".into(),
    };
    assert!(c.select(&s, id.clone()));
    let third = s.refresh(RefreshTrigger::ExternalChange).unwrap();
    assert!(std::sync::Arc::ptr_eq(&first, &third));
    c.synchronize(&s);
    assert_eq!(c.selection(&s), Some(&id));
    assert!(c.selection_is_current(&s));
    assert!(c.visible(&s).is_some());
}

#[test]
fn observable_refresh_changes_publish_a_new_snapshot() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    // (c) Current -> Stale keeps the old hash and revision but is observable.
    let path = root.join("catalog/agents.json");
    let original = std::fs::read(&path).unwrap();
    std::fs::write(&path, "broken").unwrap();
    let stale = s.refresh(RefreshTrigger::Manual).unwrap();
    assert!(!std::sync::Arc::ptr_eq(&first, &stale));
    assert_eq!(stale.revision(), first.revision());
    assert_eq!(
        stale.collection(CollectionKind::Agents).status,
        CollectionStatus::Stale
    );
    c.synchronize(&s);
    assert!(c.visible(&s).is_none());
    // (b) A content change advances the revision and clears the old result.
    std::fs::write(&path, original).unwrap();
    let current = s.refresh(RefreshTrigger::Manual).unwrap();
    assert!(current.is_current_data());
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    let t2 = std::time::SystemTime::now();
    std::fs::write(&path, "[]").unwrap();
    let changed = s.refresh(RefreshTrigger::ExternalChange).unwrap();
    let t3 = std::time::SystemTime::now();
    assert!(!std::sync::Arc::ptr_eq(&current, &changed));
    assert_eq!(changed.revision(), current.revision() + 1);
    // R4.1: the published observation carries its own load time.
    assert!(t2 <= changed.observed_at() && changed.observed_at() <= t3);
    c.synchronize(&s);
    assert!(c.visible(&s).is_none());
}

#[test]
fn refresh_publishes_partial_data_for_a_previously_unavailable_collection() {
    let (_t, root) = fixture();
    let path = root.join("catalog/agents.json");
    let mut rows: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    std::fs::write(&path, "broken").unwrap();
    let mut s = SourceSession::new();
    let t0 = std::time::SystemTime::now();
    let first = s.select(&root).unwrap();
    let t1 = std::time::SystemTime::now();
    assert!(t0 <= first.observed_at() && first.observed_at() <= t1);
    assert_eq!(
        first.collection(CollectionKind::Agents).status,
        CollectionStatus::Unavailable
    );
    // R4.5: corrected input (one valid, one tainted row) then refresh.
    rows[1]["summary"] = serde_json::json!("\u{1b}tainted");
    let rows = serde_json::json!([rows[2].clone(), rows[1].clone()]);
    std::fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let refreshed = s.refresh(RefreshTrigger::Manual).unwrap();
    let state = refreshed.collection(CollectionKind::Agents);
    assert_eq!(state.status, CollectionStatus::Partial);
    assert!(!state.issues.is_empty());
    let ids: Vec<_> = refreshed
        .catalog()
        .agents
        .iter()
        .map(|a| a.id.clone())
        .collect();
    assert_eq!(ids, ["alpha-agent"]);
    assert_eq!(refreshed.revision(), first.revision() + 1);
    assert!(refreshed.catalog().content_hash_for(&path).is_some());
    // Same as a cold select of the same bytes.
    let cold = SourceSession::new().select(&root).unwrap();
    let fresh = cold.collection(CollectionKind::Agents);
    assert_eq!(fresh.status, state.status);
    assert_eq!(fresh.count, state.count);
    let cold_ids: Vec<_> = cold.catalog().agents.iter().map(|a| a.id.clone()).collect();
    assert_eq!(cold_ids, ids);
}

#[test]
fn mcp_and_rule_text_matches_id_name_and_summary_in_documented_order() {
    let (_t, root) = fixture();
    for name in ["mcp-references.json", "rules.json"] {
        let path = root.join("catalog").join(name);
        let rows: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let mut out = Vec::new();
        for (id, entry_name, summary) in [
            ("b-entry", "Nameonlyzq entry", "plain"),
            ("B-entry", "Plain entry", "has summaryonlyzq text"),
            ("a-entry", "Plain entry", "plain"),
        ] {
            let mut row = rows[0].clone();
            row["id"] = serde_json::json!(id);
            row["name"] = serde_json::json!(entry_name);
            row["summary"] = serde_json::json!(summary);
            out.push(row);
        }
        std::fs::write(&path, serde_json::to_vec(&out).unwrap()).unwrap();
    }
    let mut s = SourceSession::new();
    let snapshot = s.select(&root).unwrap();
    let mut c = CatalogController::new();
    for kind in [CollectionKind::McpReferences, CollectionKind::Rules] {
        assert_eq!(snapshot.collection(kind).status, CollectionStatus::Current);
        for (text, expected) in [
            ("", &["a-entry", "B-entry", "b-entry"][..]),
            ("entry", &["a-entry", "B-entry", "b-entry"][..]),
            ("NAMEONLYZQ", &["b-entry"][..]),
            ("summaryonlyzq", &["B-entry"][..]),
        ] {
            let result = c.request(&s, query(kind, text)).unwrap().execute();
            assert_eq!(
                result
                    .entities()
                    .iter()
                    .map(|e| e.id.as_str())
                    .collect::<Vec<_>>(),
                expected,
                "{kind:?} {text:?}"
            );
        }
    }
}

#[test]
fn nonagent_text_sort_and_filter_intersection_are_deterministic() {
    let (_t, root) = fixture();
    let path = root.join("catalog/install-roles.json");
    std::fs::write(
        path,
        serde_json::to_vec(
            &serde_json::json!({"version":"1", "description":"fixture", "roles":{
                "z-role":{"label":"東京", "description":"café", "agents":[]},
                "a-role":{"label":"東京", "description":"café", "agents":[]},
                "A-role":{"label":"東京", "description":"café", "agents":[]}
            }}),
        )
        .unwrap(),
    )
    .unwrap();
    let mut s = SourceSession::new();
    s.select(&root).unwrap();
    let mut c = CatalogController::new();
    for text in ["", "東京", "café"] {
        let result = c
            .request(&s, query(CollectionKind::Roles, text))
            .unwrap()
            .execute();
        assert_eq!(
            result
                .entities()
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            ["A-role", "a-role", "z-role"]
        );
        assert_eq!(result.query().text, text);
    }
    for kind in [
        CollectionKind::Skills,
        CollectionKind::McpReferences,
        CollectionKind::Rules,
    ] {
        let snapshot = s.snapshot().unwrap();
        let (provider, harness) = match kind {
            CollectionKind::Skills => {
                let r = &snapshot.catalog().skills[0];
                (r.provider.to_string(), r.harnesses[0].to_string())
            }
            CollectionKind::McpReferences => {
                let r = &snapshot.catalog().mcp_refs[0];
                (r.provider.to_string(), r.harnesses[0].to_string())
            }
            _ => {
                let r = &snapshot.catalog().rules[0];
                (r.provider.to_string(), r.harnesses[0].to_string())
            }
        };
        let mut q = query(kind, "");
        q.provider = Some(provider.clone());
        q.harness = Some(harness.clone());
        assert_eq!(
            c.request(&s, q.clone()).unwrap().execute().entities().len(),
            1
        );
        q.harness = Some("nonexistent".into());
        assert!(c.request(&s, q).unwrap().execute().entities().is_empty());
        // R3.2: a non-matching provider with the matching harness is empty.
        assert_ne!(provider, "azure");
        let mut q = query(kind, "");
        q.provider = Some("azure".into());
        q.harness = Some(harness.clone());
        assert!(c.request(&s, q).unwrap().execute().entities().is_empty());
        // Matching text plus both matching filters returns the entity.
        let id = match kind {
            CollectionKind::Skills => snapshot.catalog().skills[0].id.clone(),
            CollectionKind::McpReferences => snapshot.catalog().mcp_refs[0].id.clone(),
            _ => snapshot.catalog().rules[0].id.clone(),
        };
        let mut q = query(kind, &id);
        q.provider = Some(provider);
        q.harness = Some(harness);
        let found = c.request(&s, q).unwrap().execute();
        assert_eq!(
            found
                .entities()
                .iter()
                .map(|e| e.id.as_str())
                .collect::<Vec<_>>(),
            [id.as_str()]
        );
    }
}

#[test]
fn initially_unavailable_collection_does_not_advance_for_invalid_new_bytes() {
    let (_t, root) = fixture();
    let path = root.join("catalog/agents.json");
    std::fs::write(&path, "{}").unwrap();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    assert_eq!(
        first.collection(CollectionKind::Agents).status,
        CollectionStatus::Unavailable
    );
    std::fs::write(&path, "[{}]").unwrap();
    let still_bad = s.refresh(RefreshTrigger::Manual).unwrap();
    assert_eq!(still_bad.revision(), first.revision());
    assert_eq!(
        still_bad.collection(CollectionKind::Agents).status,
        CollectionStatus::Unavailable
    );
    assert_eq!(
        still_bad.catalog().content_hashes,
        first.catalog().content_hashes
    );
    // Rejected bytes are never published as provenance, now or later.
    assert!(first.catalog().content_hash_for(&path).is_none());
    assert!(still_bad.catalog().content_hash_for(&path).is_none());
}

#[test]
fn a_partial_collection_publishes_newer_partial_observations() {
    let (_t, root) = fixture();
    let path = root.join("catalog/agents.json");
    let mut rows: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    rows[0]["summary"] = serde_json::json!("\u{1b}tainted");
    std::fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    assert_eq!(
        first.collection(CollectionKind::Agents).status,
        CollectionStatus::Partial
    );
    let unchanged = s.refresh(RefreshTrigger::Manual).unwrap();
    assert_eq!(
        unchanged.collection(CollectionKind::Agents).status,
        CollectionStatus::Partial
    );
    assert_eq!(unchanged.revision(), first.revision());
    let mut added = rows[1].clone();
    added["id"] = serde_json::json!("added-agent");
    rows.as_array_mut().unwrap().push(added);
    std::fs::write(&path, serde_json::to_vec(&rows).unwrap()).unwrap();
    let refreshed = s.refresh(RefreshTrigger::Manual).unwrap();
    assert_eq!(
        refreshed.collection(CollectionKind::Agents).status,
        CollectionStatus::Partial
    );
    assert!(
        refreshed
            .catalog()
            .agents
            .iter()
            .any(|a| a.id == "added-agent"),
        "a valid row added beside a still-tainted row must be published"
    );
    assert_eq!(refreshed.revision(), first.revision() + 1);
}

#[test]
fn optional_files_keep_last_good_data_when_a_refresh_cannot_accept_them() {
    let (_t, root) = fixture();
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
    let names = [
        "model-assignments.json",
        "model-registry.json",
        "workflows.json",
        "mods.json",
    ];
    for name in names {
        std::fs::copy(real.join(name), root.join("catalog").join(name)).unwrap();
    }
    let paths = names.map(|name| root.join("catalog").join(name));
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    assert!(first.catalog().load_errors.is_empty());
    assert!(first.is_current_data());
    let mods = first.catalog().mods.len();
    assert!(mods > 0);
    // Valid JSON the typed parsers reject, and a truncated write.
    std::fs::write(&paths[0], r#"{"unexpected":1}"#).unwrap();
    std::fs::write(&paths[1], r#"{"unexpected":1}"#).unwrap();
    std::fs::write(&paths[2], r#"{"x":1}"#).unwrap();
    std::fs::write(&paths[3], r#"{"schema_version":"#).unwrap();
    for _ in 0..2 {
        let retained = s.refresh(RefreshTrigger::ExternalChange).unwrap();
        let c = retained.catalog();
        assert!(c.model_assignments.is_some());
        assert!(c.model_registry.is_some());
        assert!(c.workflows.is_some());
        assert_eq!(c.mods.len(), mods);
        for path in &paths {
            assert_eq!(
                c.content_hash_for(path),
                first.catalog().content_hash_for(path),
                "{}",
                path.display()
            );
        }
        assert_eq!(retained.revision(), first.revision());
        assert!(!retained.is_current_data());
    }
    // A fresh load of the same rejected bytes publishes no provenance for them.
    let fresh = SourceSession::new().select(&root).unwrap();
    for path in &paths {
        assert!(
            fresh.catalog().content_hash_for(path).is_none(),
            "{}",
            path.display()
        );
    }
    for name in names {
        std::fs::copy(real.join(name), root.join("catalog").join(name)).unwrap();
    }
    let recovered = s.refresh(RefreshTrigger::Manual).unwrap();
    assert!(recovered.is_current_data());
    assert_eq!(recovered.revision(), first.revision());
}

#[test]
fn source_failure_marks_retained_data_stale_and_cannot_publish_pending_observations() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(c.accept(&s, result));
    let id = EntityId {
        collection: CollectionKind::Agents,
        id: "alpha-agent".into(),
    };
    c.select(&s, id);
    let pending = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    std::fs::remove_file(root.join("package.json")).unwrap();
    assert!(s.refresh(RefreshTrigger::Manual).is_err());
    let failed = s.snapshot().unwrap();
    assert_eq!(failed.revision(), first.revision());
    assert!(!failed.is_current_data());
    assert_eq!(
        failed.catalog().content_hashes,
        first.catalog().content_hashes
    );
    assert_eq!(failed.catalog().agents.len(), 3);
    assert!(c.visible(&s).is_none());
    assert!(c.selection(&s).is_none());
    assert!(!c.selection_is_current(&s));
    assert!(!c.accept(&s, pending));
}

#[test]
fn replaced_root_is_not_rebound_by_refresh_and_old_selection_and_result_are_rejected() {
    let (_t, root) = fixture();
    let mut s = SourceSession::new();
    let first = s.select(&root).unwrap();
    let mut c = CatalogController::new();
    let result = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    let seq = result.sequence();
    assert!(c.accept(&s, result));
    c.select(
        &s,
        EntityId {
            collection: CollectionKind::Agents,
            id: "alpha-agent".into(),
        },
    );
    let pending = c
        .request(&s, query(CollectionKind::Agents, ""))
        .unwrap()
        .execute();
    assert!(pending.sequence() > seq);
    let moved = root.with_file_name("old checkout");
    std::fs::rename(&root, &moved).unwrap();
    copy(&moved, &root);
    assert!(s.refresh(RefreshTrigger::ExternalChange).is_err());
    let failed = s.snapshot().unwrap();
    assert_eq!(failed.context(), first.context());
    assert!(!failed.is_current_data());
    assert!(!c.selection_is_current(&s));
    assert!(!c.accept(&s, pending));
    assert!(c.visible(&s).is_none());
    assert!(c.selection(&s).is_some());
    // A retained stable ID is browse-only; the stale snapshot is not current
    // evidence. Reselecting deliberately establishes a new native source context.
    s.select(&root).unwrap();
    assert_ne!(s.snapshot().unwrap().context(), first.context());
    assert!(c.selection(&s).is_none());
}

#[tokio::test]
async fn owned_watch_routes_linux_rename_delete_recreate_through_shared_refresh() {
    use std::time::Duration;
    use tokio::time::timeout;
    use vfa_engine::engine::session::WatchedSourceSession;
    let (_temp, root) = fixture();
    let mut owner = WatchedSourceSession::new();
    let first = owner.select(&root).await.unwrap();
    let path = root.join("catalog/agents.json");
    let staged = root.join("catalog/replacement.json");
    std::fs::write(&staged, "[]").unwrap();
    std::fs::rename(&staged, &path).unwrap();
    let renamed = timeout(Duration::from_secs(5), owner.next_change())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert!(renamed.catalog().agents.is_empty());
    assert_eq!(renamed.revision(), first.revision() + 1);
    std::fs::remove_file(&path).unwrap();
    let deleted = timeout(Duration::from_secs(5), owner.next_change())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(
        deleted.collection(CollectionKind::Agents).status,
        CollectionStatus::Stale
    );
    assert_eq!(deleted.revision(), renamed.revision());
    std::fs::write(&path, "[]").unwrap();
    let recreated = timeout(Duration::from_secs(5), owner.next_change())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(
        recreated.collection(CollectionKind::Agents).status,
        CollectionStatus::Empty
    );
    assert_eq!(recreated.revision(), deleted.revision());
    assert!(recreated.is_current_data());
    timeout(Duration::from_secs(5), owner.shutdown())
        .await
        .unwrap()
        .unwrap();
    // Nothing is watched: next_change waits for a select instead of resolving.
    assert!(timeout(Duration::from_millis(200), owner.next_change())
        .await
        .is_err());
}

#[tokio::test]
async fn real_old_source_notification_cannot_refresh_selected_source() {
    use std::time::Duration;
    use tokio::time::timeout;
    use vfa_engine::catalog::watcher::spawn_watcher;
    let (_temp, root) = fixture();
    let (_other_temp, other) = fixture();
    let mut session = SourceSession::new();
    let original = session.select(&root).unwrap();
    let old_context = original.context().clone();
    let (mut watch, mut events) = spawn_watcher(&root, None, &[]).unwrap();
    std::fs::write(root.join("catalog/agents.json"), "[]").unwrap();
    timeout(Duration::from_secs(5), events.recv())
        .await
        .unwrap()
        .unwrap();
    watch.shutdown_async().await.unwrap();
    let selected = session.select(&other).unwrap();
    std::fs::write(other.join("catalog/agents.json"), "[]").unwrap();
    assert!(session.refresh_external(&old_context).unwrap().is_none());
    assert!(
        std::sync::Arc::ptr_eq(&selected, &session.snapshot().unwrap()),
        "old-generation event must not even publish a new observation"
    );
    assert_eq!(session.snapshot().unwrap().catalog().agents.len(), 3);
    assert!(session
        .refresh_external(selected.context())
        .unwrap()
        .unwrap()
        .catalog()
        .agents
        .is_empty());
}

#[tokio::test]
async fn owned_source_switch_drains_old_notifications_and_watches_new_source() {
    use std::time::Duration;
    use tokio::time::timeout;
    use vfa_engine::engine::session::WatchedSourceSession;
    let (_temp, root) = fixture();
    let (_other_temp, other) = fixture();
    let mut owner = WatchedSourceSession::new();
    let old = owner.select(&root).await.unwrap();
    let selected = owner.select(&other).await.unwrap();
    assert_ne!(selected.context(), old.context());
    // Both roots change: only new-source events can reach the owned receiver.
    std::fs::write(root.join("catalog/agents.json"), "broken").unwrap();
    std::fs::write(other.join("catalog/agents.json"), "[]").unwrap();
    let observed = timeout(Duration::from_secs(5), owner.next_change())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(observed.context(), selected.context());
    assert!(observed.catalog().agents.is_empty());
    assert!(observed.is_current_data());
    timeout(Duration::from_secs(5), owner.shutdown())
        .await
        .unwrap()
        .unwrap();
}
#[test]
fn optional_catalog_files_go_through_the_checked_reader() {
    use sha2::{Digest, Sha256};
    let hex = |bytes: &[u8]| -> String {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    const WORKFLOWS: &[u8] = br#"{"version":"0.1.0","description":"fixture","workflows":[]}"#;

    // Regular optional files load, hashed from the exact bytes that were parsed.
    let (_t, root) = fixture();
    std::fs::write(root.join("catalog/workflows.json"), WORKFLOWS).unwrap();
    std::fs::write(root.join("catalog/mods.json"), b"[]").unwrap();
    let mut session = SourceSession::new();
    let snapshot = session.select(&root).unwrap();
    assert!(snapshot.catalog().workflows.is_some());
    assert!(snapshot.catalog().load_errors.is_empty());
    assert_eq!(
        snapshot
            .catalog()
            .content_hash_for(&root.join("catalog/workflows.json")),
        Some(hex(WORKFLOWS).as_str())
    );
    assert_eq!(
        snapshot
            .catalog()
            .content_hash_for(&std::path::absolute(root.join("catalog/mods.json")).unwrap()),
        Some(hex(b"[]").as_str())
    );

    // A symlink out of the selected source is refused, not followed and hashed.
    let (t, root) = fixture();
    let outside = t.path().join("outside-workflows.json");
    std::fs::write(&outside, WORKFLOWS).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, root.join("catalog/workflows.json")).unwrap();
    // Windows: a file symbolic link where this account may create one,
    // otherwise a junction (the only link it can make) under the same name.
    #[cfg(windows)]
    match std::os::windows::fs::symlink_file(&outside, root.join("catalog/workflows.json")) {
        Ok(()) => {}
        // ERROR_PRIVILEGE_NOT_HELD: no symlink privilege or Developer Mode.
        Err(error) if error.raw_os_error() == Some(1314) => {
            let directory = t.path().join("outside directory");
            std::fs::create_dir(&directory).unwrap();
            let made = std::process::Command::new("cmd")
                .args(["/C", "mklink", "/J"])
                .arg(root.join("catalog/workflows.json"))
                .arg(&directory)
                .output()
                .unwrap();
            assert!(made.status.success(), "{made:?}");
        }
        Err(error) => panic!("cannot create the link: {error}"),
    }
    let snapshot = SourceSession::new().select(&root).unwrap();
    assert!(snapshot.catalog().workflows.is_none());
    assert!(snapshot
        .catalog()
        .content_hash_for(&root.join("catalog/workflows.json"))
        .is_none());
    assert!(
        snapshot
            .catalog()
            .load_errors
            .iter()
            .any(|error| error.to_string().contains("workflows.json")),
        "the refusal is visible, not a silent absence"
    );

    // A FIFO at any optional name must not block the load. Unix-only: needs a
    // POSIX FIFO (`libc::mkfifo`), a Unix-only primitive.
    #[cfg(unix)]
    for name in [
        "mods.json",
        "workflows.json",
        "model-assignments.json",
        "model-registry.json",
    ] {
        let (t, root) = fixture();
        let fifo = std::ffi::CString::new(
            root.join("catalog")
                .join(name)
                .as_os_str()
                .as_encoded_bytes(),
        )
        .unwrap();
        // SAFETY: a valid NUL-terminated path and a plain mode; no other state.
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let loaded = SourceSession::new()
                .select(&root)
                .map(|snapshot| snapshot.catalog().load_errors.len());
            let _ = sender.send(loaded);
            drop(t);
        });
        let errors = receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("a FIFO at catalog/{name} blocked the source load"))
            .unwrap();
        assert!(errors > 0, "a FIFO at catalog/{name} is reported");
    }
}

#[tokio::test]
async fn unwatched_owner_waits_instead_of_resolving_next_change_at_once() {
    use std::time::Duration;
    use tokio::time::timeout;
    use vfa_engine::engine::session::WatchedSourceSession;
    let mut owner = WatchedSourceSession::new();
    assert!(
        timeout(Duration::from_millis(200), owner.next_change())
            .await
            .is_err(),
        "an owner with nothing to watch must not resolve next_change in a busy loop"
    );
}

// Formerly `a_burst_of_catalog_writes_is_a_bounded_number_of_reloads`.
//
// The number of reloads while a burst is still in flight grows with how long
// the writes take; no requirement bounds it and it is not asserted here. The
// exact count for a queued burst is a unit test in src/engine/session.rs.
#[tokio::test]
async fn a_delivered_burst_of_catalog_writes_is_coalesced_and_the_last_write_is_seen() {
    use std::time::{Duration, Instant};
    use tokio::time::timeout;
    use vfa_engine::engine::session::WatchedSourceSession;
    const CLASSIFIED: &str = "watcher classified change";
    const RESCAN: &str = "watcher full rescan requested";
    // Below five queued events, draining one event per reload would still
    // satisfy the bound below. All 51 names give far more; only a backend that
    // reports a rescan instead of paths can come close.
    const MIN_DELIVERED: usize = 5;
    let (temp, root) = fixture();
    // The log is process-wide: keep only the lines that name this checkout.
    let checkout = temp.path().file_name().unwrap().to_str().unwrap();
    let lines_since = |start: usize| -> Vec<String> {
        watcher_log_since(start)
            .lines()
            .filter(|line| line.contains(checkout))
            .map(str::to_owned)
            .collect()
    };
    let delivered_in = |lines: &[String]| {
        lines
            .iter()
            .filter(|line| line.contains(CLASSIFIED) || line.contains(RESCAN))
            .count()
    };
    let log = watcher_log_start();
    let mut owner = WatchedSourceSession::new();
    owner.select(&root).await.unwrap();
    let mut names: Vec<String> = (0..50).map(|n| format!("burst-{n}.json")).collect();
    for name in &names {
        std::fs::write(root.join("catalog").join(name), "[]").unwrap();
    }
    std::fs::write(root.join("catalog/agents.json"), "[]").unwrap();
    let last_write = watcher_log_start();
    names.push("agents.json".into());

    // Do not poll the owner until the burst is delivered. The deadline only
    // bounds how long a dead watcher hangs. The wait must yield: the watcher's
    // rescan worker runs on this runtime.
    let deadline = Instant::now() + Duration::from_secs(30);
    let delivered_at_start = loop {
        let lines = lines_since(log);
        let delivered = delivered_in(&lines);
        let all_named = names.iter().all(|name| {
            lines
                .iter()
                .any(|line| line.contains(CLASSIFIED) && line.contains(name.as_str()))
        });
        // A rescan stands for paths the backend could not name.
        let rescanned = lines_since(last_write)
            .iter()
            .any(|line| line.contains(RESCAN));
        if (all_named || rescanned) && delivered >= MIN_DELIVERED {
            break delivered;
        }
        assert!(
            Instant::now() < deadline,
            "the burst was not delivered: reloads=0 (not polled yet) delivered={delivered} \
             L0=unset (minimum {MIN_DELIVERED}); watcher log for this checkout:\n{}",
            lines.join("\n")
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };

    // The timeout is only this loop's exit, not a bound on the reloads.
    let mut reloads = 0;
    while let Ok(change) = timeout(Duration::from_secs(2), owner.next_change()).await {
        // A failed reload or a closed feed must report the counts and the log
        // too: it cannot be reproduced on every host this test runs on.
        match change {
            Ok(Some(_)) => reloads += 1,
            other => panic!(
                "a reload of the delivered burst did not publish a snapshot: {:?}; \
                 reloads={reloads} L0={delivered_at_start}; watcher log for this checkout:\n{}",
                other.map(|snapshot| snapshot.map(|_| "snapshot")),
                lines_since(log).join("\n")
            ),
        }
    }
    let lines = lines_since(log);
    let delivered = delivered_in(&lines);
    let report = format!(
        "reloads={reloads} delivered={delivered} L0={delivered_at_start}; \
         watcher log for this checkout:\n{}",
        lines.join("\n")
    );
    assert!(reloads >= 1, "no reload for a delivered burst: {report}");
    // One reload takes everything queued. The callback logs an event before it
    // sends it, so one logged event may miss that drain; every other reload
    // needs an event logged after the loop started.
    assert!(
        reloads <= delivered - delivered_at_start + 2,
        "the delivered burst was not coalesced: {report}"
    );
    assert!(
        owner
            .session()
            .snapshot()
            .unwrap()
            .catalog()
            .agents
            .is_empty(),
        "the last write was not observed: {report}"
    );
    owner.shutdown().await.unwrap();
}

#[tokio::test]
async fn owned_watch_ignores_writes_outside_catalog_but_sees_the_package_marker() {
    use std::time::Duration;
    use tokio::time::timeout;
    use vfa_engine::engine::session::WatchedSourceSession;
    let (_temp, root) = fixture();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::create_dir_all(root.join("target/debug")).unwrap();
    let log = watcher_log_start();
    let mut owner = WatchedSourceSession::new();
    owner.select(&root).await.unwrap();
    // FSEvents (macOS) can still report the fixture's own writes, made just
    // before the watch started; inotify cannot. Let those reloads settle before
    // the writes under test, which they cannot be confused with.
    while let Ok(change) = timeout(Duration::from_millis(1000), owner.next_change()).await {
        change.unwrap().unwrap();
        if !cfg!(target_os = "macos") {
            panic!("the catalog reloaded before anything was written");
        }
    }
    std::fs::write(root.join(".git/index"), "x").unwrap();
    std::fs::write(root.join("target/debug/build.o"), "x").unwrap();
    assert!(
        timeout(Duration::from_millis(1500), owner.next_change())
            .await
            .is_err(),
        "a write outside catalog/ reloaded the catalog under {}; watcher log since select:\n{}",
        root.display(),
        watcher_log_since(log)
    );
    std::fs::write(
        root.join("package.json"),
        r#"{"name":"@raishin/vanguard-frontier-agentic","version":"1"}"#,
    )
    .unwrap();
    timeout(Duration::from_secs(5), owner.next_change())
        .await
        .expect("a package marker change is still observed")
        .unwrap()
        .unwrap();
    // Smoke check that the capture works: whatever delivered this change, a
    // classified change or a rescan notice, was logged. The log is
    // process-wide, so a concurrent watch test could also satisfy it.
    let since = watcher_log_since(log);
    assert!(
        since.contains("watcher classified change") || since.contains("watcher rescan notice"),
        "{since}"
    );
    owner.shutdown().await.unwrap();
}

#[test]
fn a_failed_watcher_cleanup_does_not_wedge_later_selects() {
    use std::time::Duration;
    use tokio::time::timeout;
    use vfa_engine::engine::session::{WatchedSessionError, WatchedSourceSession};
    let runtime = || {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
    };
    let (_temp, root) = fixture();
    let (_other_temp, other) = fixture();
    let mut owner = WatchedSourceSession::new();
    let first = runtime();
    first.block_on(owner.select(&root)).unwrap();
    // Dropping the runtime cancels the watcher worker, so its join (the
    // cleanup result) is an error: a deterministic cleanup failure.
    drop(first);
    runtime().block_on(async {
        let failed = owner.select(&other).await;
        assert!(
            matches!(failed, Err(WatchedSessionError::Shutdown(_))),
            "{failed:?}"
        );
        let selected = owner
            .select(&other)
            .await
            .expect("a retry re-arms the watch instead of replaying the old error");
        std::fs::write(other.join("catalog/agents.json"), "[]").unwrap();
        let observed = timeout(Duration::from_secs(5), owner.next_change())
            .await
            .expect("the selected source is watched")
            .unwrap()
            .unwrap();
        assert_eq!(observed.context(), selected.context());
        assert!(observed.catalog().agents.is_empty());
        owner.shutdown().await.unwrap();
    });
}

#[tokio::test]
async fn watched_owner_operations_block_source_replacement() {
    use vfa_engine::engine::session::{SessionError, WatchedSessionError, WatchedSourceSession};
    use vfa_engine::persistence::operations::OperationStatus;
    let (_temp, root) = fixture();
    let (_other_temp, other) = fixture();
    let mut owner = WatchedSourceSession::new();
    let first = owner.select(&root).await.unwrap();
    let id = owner.register_operation().unwrap();
    let refused = owner.select(&other).await;
    assert!(
        matches!(
            refused,
            Err(WatchedSessionError::Session(SessionError::Busy))
        ),
        "{refused:?}"
    );
    assert_eq!(
        owner.session().snapshot().unwrap().context(),
        first.context()
    );
    owner
        .transition_operation(id, OperationStatus::Failed)
        .unwrap();
    owner.release_operation(id).unwrap();
    assert!(owner.operation(id).is_none());
    owner.select(&other).await.unwrap();
    owner.shutdown().await.unwrap();
}

#[test]
fn watcher_startup_failure_is_not_reported_as_a_log_destination() {
    use vfa_engine::engine::session::WatchedSessionError;
    use vfa_engine::error::TuiError;
    let text = WatchedSessionError::Watcher(TuiError::LogDestination {
        path: "/repo/catalog".into(),
        reason: "OS file watch limit reached".into(),
    })
    .to_string();
    assert!(!text.contains("log destination"), "{text}");
    assert!(text.contains("watch"), "{text}");
    assert!(text.contains("/repo/catalog"), "{text}");
    assert!(text.contains("OS file watch limit reached"), "{text}");
}
