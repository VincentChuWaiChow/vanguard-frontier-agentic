//! Fixed domain compatibility baseline under the TUI consumer lock graph.
//! Shared cases retain their independent reviewed fixtures and negative oracles.

use std::path::{Path, PathBuf};

#[path = "support/engine_cases.rs"]
mod engine_cases;

use engine_cases::TestResult;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/compatibility/core")
}

#[test]
fn public_domain_imports_and_fixed_catalog_contract() -> TestResult {
    engine_cases::public_domain_imports_and_fixed_catalog_contract(&fixtures())
}

#[test]
fn same_oracle_rejects_payload_schema_order_and_missing_fixture_mutants() -> TestResult {
    engine_cases::same_oracle_rejects_payload_schema_order_and_missing_fixture_mutants(&fixtures())
}

#[test]
fn catalog_schema_rejects_unknown_fields_and_wrong_discriminator() -> TestResult {
    engine_cases::catalog_schema_rejects_unknown_fields_and_wrong_discriminator(&fixtures())
}

#[test]
fn malformed_collection_preserves_other_collections_and_reload_retains_last_good() -> TestResult {
    engine_cases::malformed_collection_preserves_other_collections_and_reload_retains_last_good(
        &fixtures(),
    )
}

#[test]
fn missing_catalog_file_is_an_error_not_a_healthy_empty_collection() -> TestResult {
    engine_cases::missing_catalog_file_is_an_error_not_a_healthy_empty_collection(&fixtures())
}

#[test]
fn provider_catalog_sap_roundtrip_preserves_strict_unknown_rejection() -> TestResult {
    engine_cases::provider_catalog_sap_roundtrip_preserves_strict_unknown_rejection()
}

#[cfg(unix)]
#[test]
fn integrity_classifies_special_files_without_blocking() -> TestResult {
    engine_cases::integrity_classifies_special_files_without_blocking()
}

#[test]
fn integrity_hashes_listed_files_beyond_the_catalog_size_cap() -> TestResult {
    engine_cases::integrity_hashes_listed_files_beyond_the_catalog_size_cap()
}

#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
#[test]
fn integrity_report_fails_closed_on_a_file_a_lease_holds_off() -> TestResult {
    engine_cases::integrity_report_fails_closed_on_a_file_a_lease_holds_off(&fixtures())
}

#[cfg(unix)]
#[test]
fn registry_load_and_reload_refuse_special_files_without_blocking() -> TestResult {
    engine_cases::registry_load_and_reload_refuse_special_files_without_blocking()
}

#[cfg(unix)]
#[test]
fn policy_load_refuses_special_files_without_blocking() -> TestResult {
    engine_cases::policy_load_refuses_special_files_without_blocking()
}

fn copy_fixture_catalog() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    std::fs::create_dir(temp.path().join("catalog"))?;
    for entry in std::fs::read_dir(fixtures().join("catalog"))? {
        let entry = entry?;
        std::fs::copy(
            entry.path(),
            temp.path().join("catalog").join(entry.file_name()),
        )?;
    }
    Ok(temp)
}

fn edit_catalog(
    root: &Path,
    name: &str,
    change: impl FnOnce(&mut serde_json::Value),
) -> TestResult {
    let path = root.join("catalog").join(name);
    let mut value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path)?)?;
    change(&mut value);
    std::fs::write(path, serde_json::to_vec(&value)?)?;
    Ok(())
}

fn assert_single_unknown_field_error(errors: &[vfa_engine::error::TuiError]) {
    match errors {
        [vfa_engine::error::TuiError::CatalogParse { detail, .. }] => {
            assert!(detail.contains("unknown field"), "{detail}")
        }
        other => panic!("expected one catalog-parse error, got {other:?}"),
    }
}

/// R11.4: an unknown field in a catalog entry is rejected at load time, not
/// only by the model types in isolation.
#[test]
fn loading_a_catalog_entry_with_an_unknown_field_is_a_parse_error() -> TestResult {
    let temp = copy_fixture_catalog()?;
    edit_catalog(temp.path(), "agents.json", |agents| {
        agents[0]["unrecognized_contract_field"] = serde_json::json!(true)
    })?;

    let (agents, errors) = vfa_engine::catalog::loader::load_agents(temp.path());
    assert!(agents.is_empty());
    assert_single_unknown_field_error(&errors);

    let store = vfa_engine::catalog::store::CatalogStore::load(temp.path());
    assert!(store.agents.is_empty());
    assert_single_unknown_field_error(&store.load_errors);
    assert_eq!(store.skills.len(), 1);
    assert_eq!(store.mcp_refs.len(), 1);
    assert_eq!(store.rules.len(), 1);
    assert_eq!(store.roles.len(), 1);
    Ok(())
}

/// Recorded compatibility exception (design D11): the legacy
/// `CatalogStore::load` used by the TUI and headless commands keeps duplicate
/// agent, skill, MCP and rule IDs and the last value of a duplicate role key,
/// with no load error. The snapshot path rejects the same shapes, see
/// `duplicate_ids_are_named_collection_failures_and_are_kind_scoped` and
/// `duplicate_decoded_json_map_keys_do_not_silently_overwrite_roles` in
/// tests/session_contracts.rs. This pins the legacy side so a change to it is
/// a deliberate, reviewed decision.
#[test]
fn legacy_store_keeps_duplicate_ids_and_last_duplicate_role_key() -> TestResult {
    let temp = copy_fixture_catalog()?;
    for name in [
        "agents.json",
        "skills.json",
        "mcp-references.json",
        "rules.json",
    ] {
        edit_catalog(temp.path(), name, |entries| {
            let first = entries[0].clone();
            entries.as_array_mut().unwrap().push(first);
        })?;
    }
    std::fs::write(
        temp.path().join("catalog/install-roles.json"),
        r#"{"version":"fixture-1","description":"d","roles":{
            "reviewer":{"label":"First","description":"d","agents":["zeta-agent"]},
            "reviewer":{"label":"Last","description":"d","agents":["alpha-agent"]}}}"#,
    )?;

    let store = vfa_engine::catalog::store::CatalogStore::load(temp.path());
    assert!(store.load_errors.is_empty(), "{:?}", store.load_errors);
    let count = |ids: Vec<&str>, id: &str| ids.iter().filter(|candidate| **candidate == id).count();
    assert_eq!(store.agents.len(), 4);
    assert_eq!(
        count(
            store.agents.iter().map(|a| a.id.as_str()).collect(),
            "zeta-agent"
        ),
        2
    );
    assert_eq!(
        count(
            store.skills.iter().map(|s| s.id.as_str()).collect(),
            "identity-skill"
        ),
        2
    );
    assert_eq!(
        count(
            store.mcp_refs.iter().map(|m| m.id.as_str()).collect(),
            "identity-mcp"
        ),
        2
    );
    assert_eq!(
        count(
            store.rules.iter().map(|r| r.id.as_str()).collect(),
            "codex-rule"
        ),
        2
    );
    assert_eq!(store.roles.len(), 1);
    assert_eq!(store.roles["reviewer"].label, "Last");
    assert_eq!(store.roles["reviewer"].agents, ["alpha-agent"]);
    Ok(())
}
