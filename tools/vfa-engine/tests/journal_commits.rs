//! Real SQLite receipts, rollback failures, and preservation of isolated fixtures.
//! No operator profile, helper execution, replay, or public SQL backdoor is used.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use rusqlite::{params, Connection};
use serde_json::json;
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use vfa_engine::engine::profile::{ProfileError, ProfileOwner, ProfilePaths};
use vfa_engine::persistence::index::IndexManager;
use vfa_engine::persistence::operations::{
    JournalError, OperationEvent, OperationJournal, OperationStatus, MAX_PAYLOAD_BYTES,
};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

const OPERATION: &str = "834e9be9-a269-4e7c-a2f8-b613326d36ee";
const SESSION: &str = "27adc352-b625-4c43-9cc6-75b78b8a6159";
const OTHER_SESSION: &str = "e48c47d4-f4dd-4664-907a-700d455cc36e";
const APPLICATION_ID: i32 = 0x5646_4a31;

fn fixture() -> (TempDir, ProfilePaths, Arc<ProfileOwner>) {
    let fixture = tempfile::tempdir().unwrap();
    let root = fixture
        .path()
        .canonicalize()
        .unwrap()
        .join("journal Ω 空 spaces");
    let paths = ProfilePaths::resolve(Some(&root)).unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    (fixture, paths, owner)
}

fn event(sequence: u64, status: OperationStatus) -> OperationEvent {
    OperationEvent {
        operation_id: OPERATION.into(),
        session_id: SESSION.into(),
        operation_kind: "export".into(),
        event_kind: "observed".into(),
        status,
        sequence,
        observed_at: "2026-11-12T10:11:12Z".into(),
        payload: json!({"caller_redacted": "already redacted", "nested": {"z": 2, "a": 1}}),
    }
}

fn private_file(path: &Path) {
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    #[cfg(not(unix))]
    assert!(path.is_file());
}

fn hashes(paths: &ProfilePaths) -> BTreeMap<OsString, Vec<u8>> {
    fs::read_dir(paths.root())
        .unwrap()
        .filter_map(|entry| {
            let entry = entry.unwrap();
            // Windows exclusive byte-range locking denies reads through a
            // second handle. Preserve database/sidecar bytes, not lock bytes.
            if entry.path() == paths.lock_file() {
                return None;
            }
            assert!(entry.file_type().unwrap().is_file());
            Some((
                entry.file_name(),
                Sha256::digest(fs::read(entry.path()).unwrap()).to_vec(),
            ))
        })
        .collect()
}

fn count(connection: &Connection, table: &str) -> i64 {
    // Test-only SQL over fixed fixture table names, not a production API.
    assert!(["operations", "operation_events", "commit_children"].contains(&table));
    connection
        .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
            row.get(0)
        })
        .unwrap()
}

fn projection_sequence(connection: &Connection) -> i64 {
    connection
        .query_row(
            "SELECT sequence FROM operations WHERE operation_id = ?1",
            [OPERATION],
            |row| row.get(0),
        )
        .unwrap()
}

#[test]
fn actual_committed_receipts_projection_and_reopen_roundtrip() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner.clone()).unwrap();
    let first = event(1, OperationStatus::Running);
    let receipt = journal.append(first.clone()).unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    let row: (i64, String, i64, String) = database
        .query_row(
            "SELECT id, operation_id, sequence, status FROM operation_events",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        row,
        (receipt.event_id, OPERATION.into(), 1, "RUNNING".into())
    );
    assert_eq!(
        journal.event(OPERATION, 1).unwrap().unwrap().receipt,
        receipt
    );
    let mut canonical_retry = first.clone();
    canonical_retry.observed_at = "2026-11-12T12:11:12+02:00".into();
    canonical_retry.operation_id = OPERATION.to_uppercase();
    canonical_retry.payload = serde_json::from_str(
        "{\"nested\":{\"a\":1,\"z\":2},\"caller_redacted\":\"already redacted\"}",
    )
    .unwrap();
    assert_eq!(journal.append(canonical_retry).unwrap(), receipt);
    let second_receipt = journal
        .append(event(2, OperationStatus::Succeeded))
        .unwrap();
    assert_ne!(receipt.event_id, second_receipt.event_id);
    assert_eq!(count(&database, "operation_events"), 2);
    assert_eq!(count(&database, "operations"), 1);
    assert_eq!(projection_sequence(&database), 2);
    let projection = journal.operation(OPERATION).unwrap().unwrap();
    assert_eq!(projection.status, OperationStatus::Succeeded);
    assert_eq!(projection.last_event_id, second_receipt.event_id);
    assert_eq!(projection.payload, first.payload);
    drop(database);
    journal.close().unwrap();
    let reopened = OperationJournal::open(owner).unwrap();
    assert_eq!(
        reopened.event(OPERATION, 2).unwrap().unwrap().receipt,
        second_receipt
    );
    assert_eq!(
        reopened.append(first).unwrap(),
        receipt,
        "old retries cannot advance/rewind projection"
    );
    assert_eq!(reopened.operation(OPERATION).unwrap().unwrap().sequence, 2);
    reopened.close().unwrap();
}

#[test]
fn duplicate_conflicts_and_sequence_gaps_are_errors_not_receipts() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    let first = event(1, OperationStatus::Queued);
    let receipt = journal.append(first.clone()).unwrap();
    let mut variants = Vec::new();
    let mut changed = first.clone();
    changed.status = OperationStatus::Failed;
    variants.push(changed);
    let mut changed = first.clone();
    changed.session_id = OTHER_SESSION.into();
    variants.push(changed);
    let mut changed = first.clone();
    changed.operation_kind = "gate".into();
    variants.push(changed);
    let mut changed = first.clone();
    changed.event_kind = "different".into();
    variants.push(changed);
    let mut changed = first.clone();
    changed.observed_at = "2026-11-12T10:11:13Z".into();
    variants.push(changed);
    let mut changed = first.clone();
    changed.payload = json!({"different": true});
    variants.push(changed);
    for changed in variants {
        assert!(matches!(
            journal.append(changed),
            Err(JournalError::Conflict { sequence: 1, .. })
        ));
    }
    assert!(matches!(
        journal.append(event(3, OperationStatus::Succeeded)),
        Err(JournalError::Sequence {
            expected: 2,
            actual: 3
        })
    ));
    assert_eq!(journal.append(first).unwrap(), receipt);
    let database = Connection::open(paths.journal()).unwrap();
    assert_eq!(count(&database, "operation_events"), 1);
    assert_eq!(projection_sequence(&database), 1);
    journal.close().unwrap();
}

#[test]
fn invalid_dtos_are_rejected_before_any_row_is_written() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    let first = event(1, OperationStatus::Queued);
    let mut invalid = Vec::new();
    let mut changed = first.clone();
    changed.operation_id = "not a UUID".into();
    invalid.push(changed);
    let mut changed = first.clone();
    changed.session_id = "00000000-0000-0000-0000-000000000000".into();
    invalid.push(changed);
    let mut changed = first.clone();
    changed.operation_kind = "bad label\n".into();
    invalid.push(changed);
    let mut changed = first.clone();
    changed.event_kind = "a".repeat(65);
    invalid.push(changed);
    let mut changed = first.clone();
    changed.sequence = 0;
    invalid.push(changed);
    let mut changed = first.clone();
    changed.sequence = u64::MAX;
    invalid.push(changed);
    let mut changed = first.clone();
    changed.observed_at = "yesterday".into();
    invalid.push(changed);
    let mut changed = first.clone();
    changed.payload = json!("x".repeat(MAX_PAYLOAD_BYTES));
    invalid.push(changed);
    let mut changed = first.clone();
    for _ in 0..34 {
        changed.payload = json!([changed.payload]);
    }
    invalid.push(changed);
    for changed in invalid {
        assert!(matches!(
            journal.append(changed),
            Err(JournalError::InvalidData(_))
        ));
    }
    let mut unknown = serde_json::to_value(first).unwrap();
    unknown["unknown_required_field"] = json!(true);
    assert!(serde_json::from_value::<OperationEvent>(unknown).is_err());
    let database = Connection::open(paths.journal()).unwrap();
    assert_eq!(count(&database, "operation_events"), 0);
    assert_eq!(count(&database, "operations"), 0);
    journal.close().unwrap();
}

#[test]
fn real_projection_sql_failure_rolls_back_the_inserted_event() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    let first = journal.append(event(1, OperationStatus::Running)).unwrap();
    let before = journal.operation(OPERATION).unwrap().unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("CREATE TRIGGER fail_projection BEFORE UPDATE ON operations BEGIN SELECT RAISE(ABORT, 'fixture SQL failure'); END;").unwrap();
    let result = journal.append(event(2, OperationStatus::Succeeded));
    assert!(matches!(
        result,
        Err(JournalError::Sqlite {
            stage: "update operation projection",
            ..
        })
    ));
    assert_eq!(count(&database, "operation_events"), 1);
    assert_eq!(projection_sequence(&database), 1);
    assert!(journal.event(OPERATION, 2).unwrap().is_none());
    assert_eq!(journal.operation(OPERATION).unwrap().unwrap(), before);
    assert_eq!(journal.event(OPERATION, 1).unwrap().unwrap().receipt, first);
    database
        .execute_batch("DROP TRIGGER fail_projection;")
        .unwrap();
    let second = journal
        .append(event(2, OperationStatus::Succeeded))
        .unwrap();
    assert_eq!(
        journal.event(OPERATION, 2).unwrap().unwrap().receipt,
        second
    );
    assert_eq!(count(&database, "operation_events"), 2);
    journal.close().unwrap();
}

#[test]
fn actual_deferred_constraint_commit_failure_rolls_back_both_rows() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    journal.append(event(1, OperationStatus::Running)).unwrap();
    let before = journal.operation(OPERATION).unwrap().unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("
        CREATE TABLE commit_parents (id INTEGER PRIMARY KEY);
        CREATE TABLE commit_children (parent_id INTEGER REFERENCES commit_parents(id) DEFERRABLE INITIALLY DEFERRED);
        CREATE TRIGGER fail_commit AFTER INSERT ON operation_events
        BEGIN INSERT INTO commit_children VALUES (NEW.id); END;
    ").unwrap();
    let result = journal.append(event(2, OperationStatus::Succeeded));
    assert!(
        matches!(
            result,
            Err(JournalError::Sqlite {
                stage: "commit event",
                ..
            })
        ),
        "must fail at actual COMMIT, not at statement execution"
    );
    assert_eq!(count(&database, "operation_events"), 1);
    assert_eq!(count(&database, "commit_children"), 0);
    assert_eq!(projection_sequence(&database), 1);
    assert_eq!(journal.operation(OPERATION).unwrap().unwrap(), before);
    database.execute_batch("DROP TRIGGER fail_commit;").unwrap();
    let second = journal
        .append(event(2, OperationStatus::Succeeded))
        .unwrap();
    assert_eq!(
        journal
            .append(event(2, OperationStatus::Succeeded))
            .unwrap(),
        second
    );
    assert_eq!(count(&database, "operation_events"), 2);
    journal.close().unwrap();
}

#[test]
fn finite_sqlite_busy_errors_do_not_acknowledge_or_fallback() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner.clone()).unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let start = Instant::now();
    assert!(matches!(
        journal.append(event(1, OperationStatus::Queued)),
        Err(JournalError::Sqlite {
            stage: "begin event",
            ..
        })
    ));
    // A hang guard, not a latency bound: the 250 ms value is pinned without a
    // clock by operation_schema's unit tests, so CPU load cannot turn this red.
    assert!(start.elapsed() < Duration::from_secs(60));
    assert_eq!(count(&database, "operation_events"), 0);
    assert_eq!(count(&database, "operations"), 0);
    database.execute_batch("ROLLBACK;").unwrap();
    journal.append(event(1, OperationStatus::Queued)).unwrap();
    journal.close().unwrap();
    database.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let before = hashes(&paths);
    // The preflight's own 250 ms wait, pinned by order rather than by a clock
    // bound: a reader on the same lock with ten times that timeout, started
    // first under the same load, must still be waiting when the open gives up.
    // With rusqlite's 5000 ms default the reader would give up first.
    let reference = Connection::open(paths.journal()).unwrap();
    reference.busy_timeout(Duration::from_millis(2500)).unwrap();
    let (reference_done, reference_result) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let read = reference.query_row("SELECT COUNT(*) FROM sqlite_schema", [], |row| {
            row.get::<_, i64>(0)
        });
        let _ = reference_done.send(read.is_ok());
    });
    let start = Instant::now();
    let refused = OperationJournal::open(owner.clone());
    assert!(
        matches!(
            reference_result.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Empty)
        ),
        "the open's busy wait outlasted a 2500 ms reference wait"
    );
    assert!(
        matches!(
            &refused,
            Err(JournalError::Sqlite {
                stage: "check journal integrity",
                source: rusqlite::Error::SqliteFailure(failure, _),
            }) if failure.code == rusqlite::ErrorCode::DatabaseBusy
        ),
        "{:?}",
        refused.err()
    );
    assert!(start.elapsed() < Duration::from_secs(60));
    assert_eq!(hashes(&paths), before);
    assert_eq!(
        Arc::strong_count(&owner),
        1,
        "failed startup joins/drops its worker owner"
    );
    database.execute_batch("ROLLBACK;").unwrap();
    reader.join().unwrap();
    OperationJournal::open(owner).unwrap().close().unwrap();
}

#[test]
fn writer_retains_owner_until_connection_close_and_join() {
    for explicit_close in [true, false] {
        let (_fixture, paths, owner) = fixture();
        let journal = OperationJournal::open(owner.clone()).unwrap();
        drop(owner);
        assert!(matches!(
            ProfileOwner::acquire(paths.clone()),
            Err(ProfileError::Busy { .. })
        ));
        journal.append(event(1, OperationStatus::Queued)).unwrap();
        if explicit_close {
            journal.close().unwrap();
        } else {
            drop(journal);
        }
        let next_owner = ProfileOwner::acquire(paths.clone()).unwrap();
        let reopened = OperationJournal::open(Arc::new(next_owner)).unwrap();
        assert!(reopened.event(OPERATION, 1).unwrap().is_some());
        reopened.close().unwrap();
    }
}

#[test]
fn populated_legacy_index_and_live_wal_sidecars_are_byte_preserved() {
    let (_fixture, paths, owner) = fixture();
    let legacy = IndexManager::open(paths.journal().to_str().unwrap()).unwrap();
    // Master's migration 005 (audit hash version) makes a fresh legacy index v5.
    assert_eq!(legacy.schema_version, 5);
    let version: String = legacy
        .write_conn()
        .query_row(
            "SELECT value FROM schema_meta WHERE key='schema_version'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(version, "5");
    let application: i32 = legacy
        .write_conn()
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .unwrap();
    assert_eq!(application, 0);
    legacy
        .write_conn()
        .execute(
            "INSERT INTO workspace_scans VALUES (?1, 'fixture', '2026-11-12T00:00:00Z', 1, 3, 42)",
            params![paths.root().to_str().unwrap()],
        )
        .unwrap();
    private_file(paths.journal());
    let before = hashes(&paths);
    assert!(before.contains_key(&OsString::from("operations.sqlite-wal")));
    assert!(before.contains_key(&OsString::from("operations.sqlite-shm")));
    assert!(matches!(
        OperationJournal::open(owner.clone()),
        Err(JournalError::ForeignStore { application: 0 })
    ));
    assert_eq!(
        hashes(&paths),
        before,
        "refusal cannot change DB or any live sidecar bytes"
    );
    assert_eq!(Arc::strong_count(&owner), 1);
    let rows: i64 = legacy
        .write_conn()
        .query_row("SELECT COUNT(*) FROM workspace_scans", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 1);
}

#[test]
fn foreign_corrupt_newer_and_recognized_wal_stores_are_not_relabelled() {
    // Foreign identity, no journal schema.
    let (_fixture, paths, owner) = fixture();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("PRAGMA application_id=123; CREATE TABLE foreign_data (value TEXT); INSERT INTO foreign_data VALUES ('keep');").unwrap();
    drop(database);
    private_file(paths.journal());
    let before = hashes(&paths);
    assert!(matches!(
        OperationJournal::open(owner),
        Err(JournalError::ForeignStore { application: 123 })
    ));
    assert_eq!(hashes(&paths), before);

    // Corrupt bytes, not a missing optional fixture.
    let (_fixture, paths, owner) = fixture();
    fs::write(
        paths.journal(),
        b"not a SQLite database; preserve every byte",
    )
    .unwrap();
    private_file(paths.journal());
    let before = hashes(&paths);
    assert!(matches!(
        OperationJournal::open(owner),
        Err(JournalError::InvalidStore(_))
    ));
    assert_eq!(hashes(&paths), before);

    // Newer recognized identity, with real WAL/SHM files present.
    let (_fixture, paths, owner) = fixture();
    OperationJournal::open(owner.clone())
        .unwrap()
        .close()
        .unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("PRAGMA user_version=3; UPDATE journal_meta SET schema_version=3; PRAGMA journal_mode=WAL; CREATE TABLE keep_wal (id INTEGER);").unwrap();
    let before = hashes(&paths);
    assert!(before.contains_key(&OsString::from("operations.sqlite-wal")));
    assert!(matches!(
        OperationJournal::open(owner),
        Err(JournalError::NewerSchema { version: 3 })
    ));
    assert_eq!(hashes(&paths), before);
    drop(database);

    // Even a recognized/current WAL store is explicitly unsupported, not reset.
    let (_fixture, paths, owner) = fixture();
    OperationJournal::open(owner.clone())
        .unwrap()
        .close()
        .unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database
        .execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE keep_wal (id INTEGER);")
        .unwrap();
    let before = hashes(&paths);
    assert!(matches!(
        OperationJournal::open(owner),
        Err(JournalError::InvalidStore(_))
    ));
    assert_eq!(hashes(&paths), before);
}

#[test]
fn recognized_but_wrong_schema_or_metadata_is_refused_read_only() {
    for mutation in [
        "UPDATE journal_meta SET application='foreign.application';",
        "DROP TABLE operations;",
        "DELETE FROM journal_meta;",
    ] {
        let (_fixture, paths, owner) = fixture();
        OperationJournal::open(owner.clone())
            .unwrap()
            .close()
            .unwrap();
        let database = Connection::open(paths.journal()).unwrap();
        let id: i32 = database
            .pragma_query_value(None, "application_id", |row| row.get(0))
            .unwrap();
        assert_eq!(id, APPLICATION_ID);
        database.execute_batch(mutation).unwrap();
        drop(database);
        let before = hashes(&paths);
        let refused = OperationJournal::open(owner);
        assert!(
            matches!(&refused, Err(JournalError::InvalidStore(_))),
            "{mutation}: {:?}",
            refused.err()
        );
        assert_eq!(hashes(&paths), before);
    }
}

#[test]
fn forward_index_migration_preserves_events_and_failed_migration_rolls_back() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner.clone()).unwrap();
    let receipt = journal.append(event(1, OperationStatus::Running)).unwrap();
    journal.close().unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database
        .execute_batch(
            "
        DROP INDEX operation_events_session;
        UPDATE journal_meta SET schema_version=1;
        PRAGMA user_version=1;
        CREATE TRIGGER fail_migration BEFORE UPDATE ON journal_meta
        BEGIN SELECT RAISE(ABORT, 'fixture migration failure'); END;
    ",
        )
        .unwrap();
    drop(database);
    let before = hashes(&paths);
    assert!(matches!(
        OperationJournal::open(owner.clone()),
        Err(JournalError::Sqlite {
            stage: "advance journal schema",
            ..
        })
    ));
    assert_eq!(
        hashes(&paths),
        before,
        "DDL and version update rollback together"
    );
    let database = Connection::open(paths.journal()).unwrap();
    let version: i32 = database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 1);
    let indexes: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name='operation_events_session'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(indexes, 0);
    assert_eq!(count(&database, "operation_events"), 1);
    database
        .execute_batch("DROP TRIGGER fail_migration;")
        .unwrap();
    drop(database);
    let migrated = OperationJournal::open(owner).unwrap();
    assert_eq!(
        migrated.event(OPERATION, 1).unwrap().unwrap().receipt,
        receipt
    );
    assert_eq!(
        migrated.append(event(1, OperationStatus::Running)).unwrap(),
        receipt
    );
    let database = Connection::open(paths.journal()).unwrap();
    let version: i32 = database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 2);
    let indexes: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name='operation_events_session'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(indexes, 1);
    assert_eq!(count(&database, "operation_events"), 1);
    migrated.close().unwrap();
}

#[test]
fn unknown_persisted_state_is_an_error_not_a_success_or_empty_result() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    journal.append(event(1, OperationStatus::Running)).unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("PRAGMA ignore_check_constraints=ON; UPDATE operations SET status='UNKNOWN_FUTURE_STATE';").unwrap();
    assert!(matches!(
        journal.operation(OPERATION),
        Err(JournalError::InvalidData(_))
    ));
    assert!(matches!(
        journal.append(event(2, OperationStatus::Succeeded)),
        Err(JournalError::InvalidData(_))
    ));
    assert_eq!(count(&database, "operation_events"), 1);
    assert!(journal.event(OPERATION, 2).unwrap().is_none());
    journal.close().unwrap();
}

#[test]
fn inconsistent_projection_and_retry_are_rejected_without_repair() {
    for mutation in [
        "UPDATE operations SET status='SUCCEEDED' WHERE operation_id=?1",
        "UPDATE operations SET last_event_id=1 WHERE operation_id=?1",
        "UPDATE operations SET last_event_id=3 WHERE operation_id=?1",
        "UPDATE operations SET last_event_id=99999 WHERE operation_id=?1",
        "DELETE FROM operation_events WHERE operation_id=?1 AND sequence=2",
        "DELETE FROM operations WHERE operation_id=?1",
        "UPDATE operations SET payload='{}' WHERE operation_id=?1",
        "UPDATE operations SET sequence=1,last_event_id=1 WHERE operation_id=?1",
    ] {
        let (_fixture, paths, owner) = fixture();
        let journal = OperationJournal::open(owner).unwrap();
        let first = event(1, OperationStatus::Running);
        assert_eq!(journal.append(first.clone()).unwrap().event_id, 1);
        assert_eq!(
            journal
                .append(event(2, OperationStatus::Running))
                .unwrap()
                .event_id,
            2
        );
        let mut other = first.clone();
        other.operation_id = OTHER_SESSION.into();
        assert_eq!(journal.append(other).unwrap().event_id, 3);
        let database = Connection::open(paths.journal()).unwrap();
        database.pragma_update(None, "foreign_keys", false).unwrap();
        database.execute(mutation, [OPERATION]).unwrap();
        let before = hashes(&paths);
        assert!(
            matches!(
                journal.operation(OPERATION),
                Err(JournalError::InvalidStore(_))
            ),
            "{mutation}"
        );
        assert!(
            matches!(journal.append(first), Err(JournalError::InvalidStore(_))),
            "retry: {mutation}"
        );
        assert!(
            matches!(
                journal.append(event(3, OperationStatus::Succeeded)),
                Err(JournalError::InvalidStore(_))
            ),
            "advance: {mutation}"
        );
        assert_eq!(hashes(&paths), before, "never silently repair: {mutation}");
        journal.close().unwrap();
    }
}

fn rollback_journal(database: &Path) -> std::path::PathBuf {
    let mut sidecar = database.as_os_str().to_owned();
    sidecar.push("-journal");
    sidecar.into()
}

/// Leaves `target` as a crash mid-commit would: the database file already holds
/// spilled pages of an uncommitted transaction, and its hot rollback journal holds
/// the originals. SQLite's own crash tests build this state the same way, by
/// copying the database and journal pair while the writer is mid-transaction.
fn crash_copy_with_hot_journal(source: &Path, target: &Path, mutation: &str) {
    let committed = fs::read(source).unwrap();
    let writer = Connection::open(source).unwrap();
    writer
        .execute_batch("PRAGMA cache_size = 10; BEGIN IMMEDIATE;")
        .unwrap();
    writer.execute_batch(mutation).unwrap();
    writer
        .execute_batch(
            "CREATE TABLE crash_scratch (payload BLOB);
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 512)
             INSERT INTO crash_scratch SELECT zeroblob(2048) FROM n;",
        )
        .unwrap();
    let journal = rollback_journal(source);
    assert!(
        fs::metadata(&journal).unwrap().len() > 0,
        "journal must be hot"
    );
    let torn = fs::read(source).unwrap();
    assert_ne!(
        torn, committed,
        "the transaction must have spilled into the db"
    );
    fs::write(target, &torn).unwrap();
    fs::copy(&journal, rollback_journal(target)).unwrap();
    private_file(target);
    private_file(&rollback_journal(target));
    writer.execute_batch("ROLLBACK;").unwrap();
}

#[test]
fn hot_rollback_journal_of_an_owned_store_is_recovered_not_refused() {
    let (_source_fixture, source, source_owner) = fixture();
    let journal = OperationJournal::open(source_owner).unwrap();
    let receipt = journal.append(event(1, OperationStatus::Running)).unwrap();
    journal.close().unwrap();

    let (_fixture, paths, owner) = fixture();
    crash_copy_with_hot_journal(
        source.journal(),
        paths.journal(),
        "UPDATE journal_meta SET producer = 'uncommitted';",
    );
    let recovered = OperationJournal::open(owner).unwrap();
    assert_eq!(
        recovered.event(OPERATION, 1).unwrap().unwrap().receipt,
        receipt,
        "the committed event survives crash recovery"
    );
    recovered.close().unwrap();
    assert!(
        !rollback_journal(paths.journal()).exists(),
        "SQLite deletes a DELETE-mode journal once it is played back"
    );
    let database = Connection::open(paths.journal()).unwrap();
    let producer: String = database
        .query_row("SELECT producer FROM journal_meta", [], |row| row.get(0))
        .unwrap();
    assert_ne!(
        producer, "uncommitted",
        "the uncommitted transaction is rolled back"
    );
    let scratch: i64 = database
        .query_row(
            "SELECT COUNT(*) FROM sqlite_schema WHERE name = 'crash_scratch'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(scratch, 0);
}

/// Files in the profile root other than the lock file, by name.
fn profile_files(paths: &ProfilePaths) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(paths.root())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path != paths.lock_file())
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The name a new store is built under before it is linked to the journal path.
fn staging(paths: &ProfilePaths) -> std::path::PathBuf {
    paths.root().join("operations.sqlite.new")
}

#[test]
fn a_new_journal_is_published_complete_private_and_alone() {
    let (_fixture, paths, owner) = fixture();
    OperationJournal::open(owner).unwrap().close().unwrap();
    assert_eq!(profile_files(&paths), ["operations.sqlite"]);
    let database = Connection::open(paths.journal()).unwrap();
    let application: i32 = database
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .unwrap();
    let version: i32 = database
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!((application, version), (APPLICATION_ID, 2));
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = fs::metadata(paths.journal()).unwrap();
        assert_eq!((metadata.mode() & 0o777, metadata.nlink()), (0o600, 1));
    }
}

#[test]
fn zero_length_store_is_refused_not_initialized() {
    // A new store is committed under the staging name and only then linked to
    // the journal path, so an empty file there was never written by `open`:
    // it is a store truncated outside SQLite, and initializing it would
    // silently reset its data (design D8: never reset data).
    let (_fixture, paths, owner) = fixture();
    fs::write(paths.journal(), b"").unwrap();
    private_file(paths.journal());
    let before = hashes(&paths);
    let refused = OperationJournal::open(owner).map(drop);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason == "missing SQLite header"),
        "{refused:?}"
    );
    assert_eq!(hashes(&paths), before, "an empty store is not initialized");
}

#[test]
fn populated_store_truncated_outside_sqlite_is_refused_byte_for_byte() {
    let (_source_fixture, source, source_owner) = fixture();
    let journal = OperationJournal::open(source_owner).unwrap();
    for sequence in 1..=200 {
        let mut written = event(sequence, OperationStatus::Running);
        written.payload = json!({ "filler": "x".repeat(2048) });
        journal.append(written).unwrap();
    }
    journal.close().unwrap();
    let store = fs::read(source.journal()).unwrap();
    let page = match u16::from_be_bytes([store[16], store[17]]) {
        1 => 65_536,
        size => usize::from(size),
    };
    assert!(
        store.len() >= 8 * page && store.len() % page == 0,
        "the store must span several whole pages"
    );
    for length in [
        0,
        99,
        100,
        page,
        store.len() / 2 / page * page,
        store.len() - page,
        store.len() - 1,
    ] {
        let (_fixture, paths, owner) = fixture();
        fs::write(paths.journal(), &store[..length]).unwrap();
        private_file(paths.journal());
        let before = hashes(&paths);
        let refused = OperationJournal::open(owner).map(drop);
        assert!(
            refused.is_err(),
            "truncated to {length} of {} bytes: {refused:?}",
            store.len()
        );
        assert_eq!(
            hashes(&paths),
            before,
            "truncated to {length}: no repair or reset"
        );
    }
}

#[test]
fn interrupted_creation_does_not_poison_the_journal_path() {
    // A crash while `open` builds a new store leaves at most the staging file
    // and its SQLite sidecars; the journal path itself stays absent. The next
    // open discards those leftovers and builds the store again.
    let scratch = tempfile::tempdir().unwrap();
    let empty = scratch.path().join("reserved.sqlite");
    fs::write(&empty, b"").unwrap();
    for case in ["empty reservation", "torn first commit", "stray sidecars"] {
        let (_fixture, paths, owner) = fixture();
        let staged = staging(&paths);
        match case {
            "empty reservation" => fs::write(&staged, b"").unwrap(),
            "torn first commit" => crash_copy_with_hot_journal(&empty, &staged, "SELECT 1;"),
            _ => {
                for suffix in ["-wal", "-shm"] {
                    let mut name = staged.clone().into_os_string();
                    name.push(suffix);
                    fs::write(&name, b"left by another program").unwrap();
                }
            }
        }
        assert!(
            !profile_files(&paths).is_empty(),
            "{case}: leftovers planted"
        );
        let journal = OperationJournal::open(owner).unwrap();
        journal.append(event(1, OperationStatus::Running)).unwrap();
        journal.close().unwrap();
        assert_eq!(profile_files(&paths), ["operations.sqlite"], "{case}");
        assert_eq!(
            header_application_id(paths.journal()),
            APPLICATION_ID,
            "{case}"
        );
    }

    // Linked but not yet unlinked: the staging name is a second link to the
    // published store, whose committed data must survive.
    let (_source_fixture, source, source_owner) = fixture();
    let journal = OperationJournal::open(source_owner).unwrap();
    let receipt = journal.append(event(1, OperationStatus::Running)).unwrap();
    journal.close().unwrap();
    let (_fixture, paths, owner) = fixture();
    fs::copy(source.journal(), paths.journal()).unwrap();
    private_file(paths.journal());
    fs::hard_link(paths.journal(), staging(&paths)).unwrap();
    let journal = OperationJournal::open(owner).unwrap();
    assert_eq!(
        journal.event(OPERATION, 1).unwrap().unwrap().receipt,
        receipt
    );
    journal.close().unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(profile_files(&paths), ["operations.sqlite"]);
        assert_eq!(fs::metadata(paths.journal()).unwrap().nlink(), 1);
    }
    // Windows recognizes the second link as Unix does, by identity: volume
    // serial number and 128-bit file identifier instead of device and inode.
    // Only the staging name is removed; the store and its receipt remain.
    #[cfg(windows)]
    {
        assert_eq!(profile_files(&paths), ["operations.sqlite"]);
        let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
        let journal = OperationJournal::open(owner).unwrap();
        assert_eq!(
            journal.event(OPERATION, 1).unwrap().unwrap().receipt,
            receipt
        );
        journal.close().unwrap();
    }
}

/// A link under the journal or rollback-journal name is refused before SQLite
/// sees it, and nothing it names is created, played back or deleted. The link
/// is a junction unless this account may create a file symbolic link.
#[cfg(windows)]
#[test]
fn windows_linked_journal_or_sidecar_is_refused_as_found() {
    fn junction(target: &Path, link: &Path) {
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .output()
            .unwrap();
        assert!(made.status.success(), "{made:?}");
    }
    fn link(target: &Path, link_path: &Path, directory: &Path) {
        match std::os::windows::fs::symlink_file(target, link_path) {
            Ok(()) => {}
            // ERROR_PRIVILEGE_NOT_HELD: no symlink privilege or Developer Mode.
            Err(error) if error.raw_os_error() == Some(1314) => junction(directory, link_path),
            Err(error) => panic!("cannot create the link: {error}"),
        }
    }
    let (_source_fixture, source, source_owner) = fixture();
    OperationJournal::open(source_owner)
        .unwrap()
        .close()
        .unwrap();

    // The journal path itself.
    let (fixture_dir, paths, owner) = fixture();
    let elsewhere = fixture_dir.path().join("planted.sqlite");
    fs::copy(source.journal(), &elsewhere).unwrap();
    let directory = fixture_dir.path().join("planted directory");
    fs::create_dir(&directory).unwrap();
    link(&elsewhere, paths.journal(), &directory);
    let planted = fs::read(&elsewhere).unwrap();
    let refused = OperationJournal::open(owner).map(drop);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("journal must be a regular non-symlink file")),
        "{refused:?}"
    );
    assert!(fs::symlink_metadata(paths.journal())
        .unwrap()
        .file_type()
        .is_symlink());
    assert_eq!(fs::read(&elsewhere).unwrap(), planted);
    assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);

    // The rollback journal beside a store that needs playback.
    let (fixture_dir, paths, owner) = fixture();
    crash_copy_with_hot_journal(source.journal(), paths.journal(), "SELECT 1;");
    let sidecar = rollback_journal(paths.journal());
    let moved = fixture_dir.path().join("planted-journal");
    fs::rename(&sidecar, &moved).unwrap();
    let directory = fixture_dir.path().join("planted directory");
    fs::create_dir(&directory).unwrap();
    link(&moved, &sidecar, &directory);
    let database = fs::read(paths.journal()).unwrap();
    let planted = fs::read(&moved).unwrap();
    let refused = OperationJournal::open(owner).map(drop);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("rollback journal")),
        "{refused:?}"
    );
    assert_eq!(fs::read(paths.journal()).unwrap(), database);
    assert_eq!(fs::read(&moved).unwrap(), planted);
    assert!(fs::symlink_metadata(&sidecar)
        .unwrap()
        .file_type()
        .is_symlink());
}

/// Profile root for the re-executed child of the test below.
#[cfg(unix)]
const FAILING_CREATION_ROOT: &str = "VFA_JOURNAL_FAILING_CREATION_ROOT";

#[cfg(unix)]
#[test]
fn creation_that_fails_mid_commit_leaves_the_journal_path_absent() {
    // A real failure inside `create`, not planted leftovers. The file-size
    // limit is process-wide, so a re-executed copy of this test opens the new
    // journal with writes past 512 bytes refused, and its first commit fails.
    if let Some(root) = std::env::var_os(FAILING_CREATION_ROOT) {
        let limit = libc::rlimit {
            rlim_cur: 512,
            rlim_max: 512,
        };
        // SAFETY: plain libc calls with a valid pointer, in the child only.
        unsafe {
            assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_IGN), libc::SIG_ERR);
            assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
        }
        let paths = ProfilePaths::resolve(Some(Path::new(&root))).unwrap();
        let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
        let failed = OperationJournal::open(owner).map(drop);
        assert!(
            matches!(failed, Err(JournalError::Sqlite { .. })),
            "{failed:?}"
        );
        return;
    }
    let (_fixture, paths, owner) = fixture();
    drop(owner);
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "creation_that_fails_mid_commit_leaves_the_journal_path_absent",
            "--test-threads=1",
        ])
        .env(FAILING_CREATION_ROOT, paths.root())
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&child.stdout).into_owned()
        + &String::from_utf8_lossy(&child.stderr);
    assert!(
        child.status.success() && report.contains("1 passed"),
        "{report}"
    );
    let left = profile_files(&paths);
    assert!(
        !left.is_empty()
            && left
                .iter()
                .all(|name| name.starts_with("operations.sqlite.new")),
        "only staging leftovers: {left:?}"
    );
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    journal.append(event(1, OperationStatus::Running)).unwrap();
    journal.close().unwrap();
    assert_eq!(profile_files(&paths), ["operations.sqlite"]);
}

#[test]
fn a_file_under_the_staging_name_beside_a_store_is_left_alone() {
    // Only a second link to the published store is a leftover of `create`;
    // a store's open never deletes any other file under the staging name.
    let (_fixture, paths, owner) = fixture();
    OperationJournal::open(owner).unwrap().close().unwrap();
    fs::write(staging(&paths), b"kept by the user").unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    OperationJournal::open(owner).unwrap().close().unwrap();
    assert_eq!(fs::read(staging(&paths)).unwrap(), b"kept by the user");

    let (_fixture, paths, owner) = fixture();
    fs::write(paths.journal(), [7u8; 4096]).unwrap();
    private_file(paths.journal());
    fs::write(staging(&paths), b"kept by the user").unwrap();
    let before = hashes(&paths);
    let refused = OperationJournal::open(owner).map(drop);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(_))),
        "{refused:?}"
    );
    assert_eq!(hashes(&paths), before, "nothing deleted or initialized");
}

#[test]
fn rollback_journal_without_its_store_is_refused_not_discarded() {
    // With no store beside it, SQLite would delete a rollback journal (beside
    // an empty file) or play it back into the new store. It is evidence of a
    // store that went missing, so nothing is created and it is left as found.
    let (_source_fixture, source, source_owner) = fixture();
    OperationJournal::open(source_owner)
        .unwrap()
        .close()
        .unwrap();
    let (_fixture, paths, owner) = fixture();
    crash_copy_with_hot_journal(source.journal(), paths.journal(), "SELECT 1;");
    fs::remove_file(paths.journal()).unwrap();
    let before = hashes(&paths);
    assert_eq!(profile_files(&paths), ["operations.sqlite-journal"]);
    let refused = OperationJournal::open(owner).map(drop);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("rollback journal")),
        "{refused:?}"
    );
    assert_eq!(
        hashes(&paths),
        before,
        "nothing created, played back or deleted"
    );
}

fn header_application_id(path: &Path) -> i32 {
    let header = fs::read(path).unwrap();
    i32::from_be_bytes(header[68..72].try_into().unwrap())
}

#[test]
fn hot_rollback_journal_of_a_foreign_store_is_refused_byte_for_byte() {
    let scratch = tempfile::tempdir().unwrap();
    let foreign = scratch.path().join("foreign.sqlite");
    Connection::open(&foreign)
        .unwrap()
        .execute_batch(
            "PRAGMA application_id = 123; CREATE TABLE foreign_data (value TEXT);
             INSERT INTO foreign_data VALUES ('keep');",
        )
        .unwrap();
    let (_fixture, paths, owner) = fixture();
    crash_copy_with_hot_journal(&foreign, paths.journal(), "DELETE FROM foreign_data;");
    let before = hashes(&paths);
    assert!(before.contains_key(&OsString::from("operations.sqlite-journal")));
    assert!(matches!(
        OperationJournal::open(owner),
        Err(JournalError::ForeignStore { application: 123 })
    ));
    assert_eq!(hashes(&paths), before, "no playback into a foreign store");
}

/// Unix-only: the private-file predicate (owner, 0600, single link) is a unix
/// permission contract. On Windows, privacy rests on the data root's inherited
/// ACL, which `ProfilePaths` treats as a platform admission requirement.
#[cfg(unix)]
#[test]
fn hot_journal_sidecar_must_be_private_before_it_may_rewrite_the_store() {
    let (_source_fixture, source, source_owner) = fixture();
    OperationJournal::open(source_owner)
        .unwrap()
        .close()
        .unwrap();

    // A sidecar readable by others is not one SQLite created for this store.
    let (_fixture, paths, owner) = fixture();
    crash_copy_with_hot_journal(source.journal(), paths.journal(), "SELECT 1;");
    fs::set_permissions(
        rollback_journal(paths.journal()),
        fs::Permissions::from_mode(0o644),
    )
    .unwrap();
    let before = hashes(&paths);
    let refused = OperationJournal::open(owner);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("rollback journal")),
        "{:?}",
        refused.err()
    );
    assert_eq!(
        hashes(&paths),
        before,
        "a refused journal is not played back"
    );

    // A symlinked sidecar. SQLite's unixOpen opens with O_NOFOLLOW, so it would
    // refuse this anyway; only the InvalidStore("... rollback journal ...")
    // match below shows our own sidecar check refused it first.
    {
        let (_fixture, paths, owner) = fixture();
        crash_copy_with_hot_journal(source.journal(), paths.journal(), "SELECT 1;");
        let sidecar = rollback_journal(paths.journal());
        let elsewhere = _fixture.path().join("planted-journal");
        fs::rename(&sidecar, &elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, &sidecar).unwrap();
        let database = fs::read(paths.journal()).unwrap();
        let planted = fs::read(&elsewhere).unwrap();
        let refused = OperationJournal::open(owner);
        assert!(
            matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("rollback journal")),
            "{:?}",
            refused.err()
        );
        assert_eq!(fs::read(paths.journal()).unwrap(), database);
        assert_eq!(fs::read(&elsewhere).unwrap(), planted);
        assert!(fs::symlink_metadata(&sidecar)
            .unwrap()
            .file_type()
            .is_symlink());
    }
}

#[test]
fn identity_is_rechecked_after_playback_not_trusted_from_the_torn_header() {
    // A foreign store whose uncommitted transaction relabelled page 1 as ours.
    // The btree pins page 1 for the whole transaction, so it only reaches the
    // file during commit; patch it in as a crash just after that write would.
    // The torn header passes the first inspection, playback restores the
    // committed foreign page 1, and the second inspection must refuse it.
    let scratch = tempfile::tempdir().unwrap();
    let foreign = scratch.path().join("foreign.sqlite");
    Connection::open(&foreign)
        .unwrap()
        .execute_batch(
            "PRAGMA application_id = 123; CREATE TABLE foreign_data (value TEXT);
             INSERT INTO foreign_data VALUES ('keep');",
        )
        .unwrap();
    let (_fixture, paths, owner) = fixture();
    crash_copy_with_hot_journal(&foreign, paths.journal(), "SELECT 1;");
    {
        use std::io::{Seek, SeekFrom, Write};
        let mut torn = fs::OpenOptions::new()
            .write(true)
            .open(paths.journal())
            .unwrap();
        torn.seek(SeekFrom::Start(60)).unwrap();
        torn.write_all(&2_i32.to_be_bytes()).unwrap(); // user_version
        torn.seek(SeekFrom::Start(68)).unwrap();
        torn.write_all(&APPLICATION_ID.to_be_bytes()).unwrap();
    }
    assert_eq!(header_application_id(paths.journal()), APPLICATION_ID);
    assert!(matches!(
        OperationJournal::open(owner),
        Err(JournalError::ForeignStore { application: 123 })
    ));
    assert_eq!(
        header_application_id(paths.journal()),
        123,
        "playback restored the committed foreign page 1"
    );
    let database = Connection::open(paths.journal()).unwrap();
    let kept: String = database
        .query_row("SELECT value FROM foreign_data", [], |row| row.get(0))
        .unwrap();
    assert_eq!(kept, "keep");
}

#[test]
fn torn_first_commit_at_the_journal_path_is_refused_byte_for_byte() {
    // The btree pins page 1 until commit, so a first transaction that spills
    // leaves later pages on disk and a zero header: no identity to inspect.
    // New stores are committed under the staging name before they are linked
    // in, so this state at the journal path was not left by `open`; playback
    // would rewrite the file before its identity could be checked.
    let scratch = tempfile::tempdir().unwrap();
    let empty = scratch.path().join("reserved.sqlite");
    fs::write(&empty, b"").unwrap();
    let (_fixture, paths, owner) = fixture();
    crash_copy_with_hot_journal(&empty, paths.journal(), "SELECT 1;");
    let torn = fs::read(paths.journal()).unwrap();
    assert!(torn.len() > 100 && torn[..16].iter().all(|byte| *byte == 0));
    let before = hashes(&paths);
    let refused = OperationJournal::open(owner).map(drop);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason == "invalid SQLite header"),
        "{refused:?}"
    );
    assert_eq!(hashes(&paths), before, "no playback, no initialization");
}

#[test]
fn unidentified_files_beside_a_rollback_journal_are_refused_before_playback() {
    // Playback rewrites the file before its identity can be checked, so a file
    // whose header does not identify this journal is refused byte-for-byte.
    let scratch = tempfile::tempdir().unwrap();
    let empty = scratch.path().join("reserved.sqlite");
    fs::write(&empty, b"").unwrap();
    let foreign = scratch.path().join("foreign.sqlite");
    Connection::open(&foreign)
        .unwrap()
        .execute_batch(
            "PRAGMA application_id = 123; CREATE TABLE foreign_data (value TEXT);
             INSERT INTO foreign_data VALUES ('keep');",
        )
        .unwrap();
    let short_foreign = fs::read(&foreign).unwrap()[..99].to_vec();
    let zero_magic = [vec![0; 16], vec![b'A'; 184]].concat();
    for (case, journal_of, store) in [
        ("short foreign header", &empty, Some(short_foreign)),
        ("zero magic, nonzero header", &empty, Some(zero_magic)),
        ("zero header, populated journal", &foreign, None),
    ] {
        let (_fixture, paths, owner) = fixture();
        crash_copy_with_hot_journal(journal_of, paths.journal(), "SELECT 1;");
        match store {
            Some(bytes) => fs::write(paths.journal(), bytes).unwrap(),
            None => {
                use std::io::Write;
                let mut torn = fs::OpenOptions::new()
                    .write(true)
                    .open(paths.journal())
                    .unwrap();
                torn.write_all(&[0; 100]).unwrap();
            }
        }
        let before = hashes(&paths);
        let refused = OperationJournal::open(owner).map(drop);
        assert!(
            matches!(refused, Err(JournalError::InvalidStore(_))),
            "{case}: {refused:?}"
        );
        assert_eq!(hashes(&paths), before, "{case}");
    }
}

#[test]
fn float_payloads_read_back_as_they_were_written() {
    // The canonical readback re-parses stored payload text; a parse one ULP
    // off would refuse an ordinary float payload as noncanonical.
    let (_fixture, _paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    let mut written = event(1, OperationStatus::Running);
    written.payload = json!({"ratio": 0.49649365599282835});
    journal.append(written.clone()).unwrap();
    let current = journal.operation(OPERATION).unwrap().unwrap();
    assert_eq!(current.payload, written.payload);
    journal.close().unwrap();
}

#[test]
fn stray_wal_and_shm_sidecars_are_refused_before_sqlite_can_adopt_them() {
    let (_source_fixture, source, source_owner) = fixture();
    OperationJournal::open(source_owner)
        .unwrap()
        .close()
        .unwrap();
    for (name, absent_store) in [
        ("operations.sqlite-wal", false),
        ("operations.sqlite-shm", false),
        ("operations.sqlite-wal", true),
    ] {
        let (_fixture, paths, owner) = fixture();
        // Beside an absent store, SQLite would adopt or delete the sidecar
        // once a new store appears at the journal path.
        if !absent_store {
            fs::copy(source.journal(), paths.journal()).unwrap();
            private_file(paths.journal());
        }
        let stray = paths.root().join(name);
        fs::write(&stray, b"left beside a restored copy").unwrap();
        private_file(&stray);
        let before = hashes(&paths);
        let refused = OperationJournal::open(owner);
        assert!(
            matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("WAL stores are not admitted")),
            "{name}: {:?}",
            refused.err()
        );
        assert_eq!(hashes(&paths), before, "{name}: nothing merged or deleted");
    }
}

#[cfg(unix)]
#[test]
fn unvetted_journal_sidecars_cannot_be_played_back_dropped_or_block() {
    // A journal beside an absent store is vetted, not left for SQLite to
    // discard or play back into the new store.
    let (_fixture, paths, owner) = fixture();
    let sidecar = rollback_journal(paths.journal());
    fs::write(&sidecar, b"\xd9\xd5\x05\xf9\x20\xa1\x63\xd7").unwrap();
    fs::set_permissions(&sidecar, fs::Permissions::from_mode(0o644)).unwrap();
    let before = hashes(&paths);
    let refused = OperationJournal::open(owner);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.contains("rollback journal")),
        "{:?}",
        refused.err()
    );
    assert_eq!(hashes(&paths), before, "the sidecar is not deleted");

    // A FIFO at the journal name is refused, not opened by SQLite's hot-journal probe.
    let (_source_fixture, source, source_owner) = fixture();
    OperationJournal::open(source_owner)
        .unwrap()
        .close()
        .unwrap();
    let (fixture_dir, paths, owner) = fixture();
    fs::copy(source.journal(), paths.journal()).unwrap();
    private_file(paths.journal());
    let fifo = std::ffi::CString::new(
        rollback_journal(paths.journal())
            .as_os_str()
            .as_encoded_bytes(),
    )
    .unwrap();
    // SAFETY: a valid NUL-terminated path and a plain mode; no other state.
    assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
    let (sender, receiver) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let _ = sender.send(OperationJournal::open(owner).map(|journal| journal.close()));
    });
    let opened = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("a FIFO at operations.sqlite-journal blocked OperationJournal::open");
    worker.join().unwrap();
    assert!(
        matches!(&opened, Err(JournalError::InvalidStore(reason)) if reason.contains("rollback journal")),
        "{:?}",
        opened.as_ref().err()
    );
    drop(fixture_dir);
}

#[test]
fn reads_see_one_snapshot_while_another_handle_commits() {
    // Two handles on one profile: without one read transaction, a commit can
    // land between the reader's separate SELECTs and read as corruption. Busy
    // errors under a live writer are finite and transient; corruption is not.
    let (_fixture, _paths, owner) = fixture();
    let reader = OperationJournal::open(owner.clone()).unwrap();
    let writer = OperationJournal::open(owner).unwrap();
    writer.append(event(1, OperationStatus::Running)).unwrap();
    let done = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for sequence in 2..=1000 {
                writer
                    .append(event(sequence, OperationStatus::Running))
                    .unwrap();
            }
            done.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        while !done.load(std::sync::atomic::Ordering::SeqCst) {
            for result in [
                reader.operation(OPERATION).map(drop),
                reader.recovery_page(None).map(drop),
            ] {
                match &result {
                    Ok(()) => {}
                    Err(JournalError::Sqlite {
                        source: rusqlite::Error::SqliteFailure(failure, _),
                        ..
                    }) if matches!(
                        failure.code,
                        rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
                    ) => {}
                    other => panic!("{other:?}"),
                }
            }
        }
    });
    reader.close().unwrap();
    writer.close().unwrap();
}

/// Set in the re-executed child of the test below.
const IN_FLIGHT_CHILD: &str = "VFA_JOURNAL_IN_FLIGHT_CHILD";

#[test]
fn an_open_waits_for_a_journal_request_in_flight() {
    // An open closes descriptors of the store while it inspects it, and
    // close(2) drops every POSIX lock this process holds on it, SQLite's
    // included, so it must not run while a handle's request is in flight.
    //
    // The open fence is process-wide, so the opens of the other tests in this
    // binary hold it too. Under that load the append below can still be
    // waiting to enter its request when the open starts; the open then runs
    // first, as the fence allows, and the order checked here proves nothing.
    // That was seen on Windows, where opens are slower: the append returned
    // more than the busy timeout after the open finished. A re-executed copy
    // of this test runs alone, so its append is in flight before the open.
    if std::env::var_os(IN_FLIGHT_CHILD).is_none() {
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "an_open_waits_for_a_journal_request_in_flight",
                "--test-threads=1",
            ])
            .env(IN_FLIGHT_CHILD, "1")
            .output()
            .unwrap();
        let report = String::from_utf8_lossy(&child.stdout).into_owned()
            + &String::from_utf8_lossy(&child.stderr);
        assert!(
            child.status.success() && report.contains("1 passed"),
            "{report}"
        );
        return;
    }
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner.clone()).unwrap();
    journal.append(event(1, OperationStatus::Running)).unwrap();
    // Another connection holds the write lock, so the next append stays in its
    // request until SQLite's busy timeout ends it.
    let editor = Connection::open(paths.journal()).unwrap();
    editor.execute_batch("BEGIN IMMEDIATE").unwrap();
    let (appended, opened) = std::thread::scope(|scope| {
        let append = scope.spawn(|| {
            let busy = journal.append(event(2, OperationStatus::Running)).is_err();
            (Instant::now(), busy)
        });
        std::thread::sleep(Duration::from_millis(100));
        let open = scope.spawn(|| {
            let ok = OperationJournal::open(owner.clone())
                .and_then(OperationJournal::close)
                .is_ok();
            (Instant::now(), ok)
        });
        (append.join().unwrap(), open.join().unwrap())
    });
    editor.execute_batch("ROLLBACK").unwrap();
    assert!(
        appended.1,
        "the append did not meet the other connection's lock"
    );
    assert!(opened.1, "the open failed");
    assert!(
        opened.0 >= appended.0,
        "an open ran while a request was in flight"
    );
    journal.close().unwrap();
}

#[test]
fn concurrent_opens_of_one_profile_do_not_fail_a_healthy_store() {
    for legacy_v1 in [false, true] {
        for _ in 0..20 {
            let (_fixture, paths, owner) = fixture();
            if legacy_v1 {
                OperationJournal::open(owner.clone())
                    .unwrap()
                    .close()
                    .unwrap();
                Connection::open(paths.journal())
                    .unwrap()
                    .execute_batch(
                        "DROP INDEX operation_events_session;
                         UPDATE journal_meta SET schema_version=1; PRAGMA user_version=1;",
                    )
                    .unwrap();
            }
            let barrier = std::sync::Barrier::new(2);
            std::thread::scope(|scope| {
                let opens: Vec<_> = (0..2)
                    .map(|_| {
                        scope.spawn(|| {
                            barrier.wait();
                            OperationJournal::open(owner.clone()).map(OperationJournal::close)
                        })
                    })
                    .collect();
                for open in opens {
                    let result = open.join().unwrap();
                    assert!(
                        matches!(result, Ok(Ok(()))),
                        "legacy_v1={legacy_v1}: {result:?}"
                    );
                }
            });
        }
    }
}

#[test]
fn noncanonical_persisted_time_or_session_text_is_refused_not_cleaned_up() {
    for mutation in [
        "UPDATE operation_events SET observed_at='2026-11-12T12:11:12+02:00' WHERE operation_id=?1",
        "UPDATE operation_events SET session_id=upper(session_id) WHERE operation_id=?1",
        "UPDATE operations SET observed_at='2026-11-12T12:11:12+02:00' WHERE operation_id=?1",
        "UPDATE operations SET session_id=upper(session_id) WHERE operation_id=?1",
    ] {
        let (_fixture, paths, owner) = fixture();
        let journal = OperationJournal::open(owner).unwrap();
        let first = event(1, OperationStatus::Running);
        journal.append(first.clone()).unwrap();
        let database = Connection::open(paths.journal()).unwrap();
        database.execute(mutation, [OPERATION]).unwrap();
        let before = hashes(&paths);
        let read = journal.operation(OPERATION);
        assert!(
            matches!(read, Err(JournalError::InvalidData(_))),
            "{mutation}: {read:?}"
        );
        let retry = journal.append(first);
        assert!(
            matches!(retry, Err(JournalError::InvalidData(_))),
            "retry: {mutation}: {retry:?}"
        );
        let advance = journal.append(event(2, OperationStatus::Succeeded));
        assert!(
            matches!(advance, Err(JournalError::InvalidData(_))),
            "advance: {mutation}: {advance:?}"
        );
        assert_eq!(hashes(&paths), before, "never silently repair: {mutation}");
        journal.close().unwrap();
    }
}

#[test]
fn negative_zero_payload_is_not_a_duplicate_of_zero() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    let mut first = event(1, OperationStatus::Running);
    first.payload = json!({"v": -0.0});
    journal.append(first.clone()).unwrap();
    let mut zero = first.clone();
    zero.payload = json!({"v": 0.0});
    let retry = journal.append(zero);
    assert!(
        matches!(retry, Err(JournalError::Conflict { sequence: 1, .. })),
        "{retry:?}"
    );
    // A projection whose text differs from its event only by the zero's sign.
    let database = Connection::open(paths.journal()).unwrap();
    database
        .execute(
            "UPDATE operations SET payload='{\"v\":0.0}' WHERE operation_id=?1",
            [OPERATION],
        )
        .unwrap();
    let read = journal.operation(OPERATION);
    assert!(
        matches!(read, Err(JournalError::InvalidStore(_))),
        "{read:?}"
    );
    journal.close().unwrap();
}

#[test]
fn full_request_queue_is_refused_without_blocking() {
    // The writer stalls in its finite busy wait behind an external lock, so
    // more callers than the 32-request queue holds must see QueueFull at once.
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner).unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    database.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let barrier = std::sync::Barrier::new(64);
    let (sender, receiver) = std::sync::mpsc::channel();
    let results: Vec<_> = std::thread::scope(|scope| {
        for _ in 0..64 {
            let (sender, barrier, journal) = (sender.clone(), &barrier, &journal);
            scope.spawn(move || {
                barrier.wait();
                let _ = sender.send(journal.append(event(1, OperationStatus::Queued)));
            });
        }
        drop(sender);
        let mut locked = true;
        receiver
            .iter()
            .inspect(|result| {
                if locked && matches!(result, Err(JournalError::QueueFull)) {
                    database.execute_batch("ROLLBACK;").unwrap();
                    locked = false;
                }
            })
            .collect()
    });
    assert!(results
        .iter()
        .any(|result| matches!(result, Err(JournalError::QueueFull))));
    assert!(results.iter().all(|result| matches!(
        result,
        Ok(_)
            | Err(JournalError::QueueFull)
            | Err(JournalError::Sqlite {
                stage: "begin event",
                ..
            })
    )));
    assert_eq!(count(&database, "operation_events"), 1);
    journal.close().unwrap();
}

#[test]
fn structurally_corrupt_store_with_an_intact_header_is_refused_byte_for_byte() {
    let (_fixture, paths, owner) = fixture();
    let journal = OperationJournal::open(owner.clone()).unwrap();
    journal.append(event(1, OperationStatus::Running)).unwrap();
    journal.close().unwrap();
    let database = Connection::open(paths.journal()).unwrap();
    let root: i64 = database
        .query_row(
            "SELECT rootpage FROM sqlite_schema WHERE name = 'operation_events'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let page_size: i64 = database
        .pragma_query_value(None, "page_size", |row| row.get(0))
        .unwrap();
    drop(database);
    {
        // Overwrite the b-tree page's cell count; the 100-byte header is untouched.
        use std::io::{Seek, SeekFrom, Write};
        let mut file = fs::OpenOptions::new()
            .write(true)
            .open(paths.journal())
            .unwrap();
        file.seek(SeekFrom::Start(((root - 1) * page_size + 3) as u64))
            .unwrap();
        file.write_all(&[0xff, 0xf0]).unwrap();
    }
    private_file(paths.journal());
    let before = hashes(&paths);
    let refused = OperationJournal::open(owner);
    assert!(
        matches!(&refused, Err(JournalError::InvalidStore(reason)) if reason.starts_with("integrity check")),
        "{:?}",
        refused.err()
    );
    assert_eq!(hashes(&paths), before, "nothing repaired or re-initialized");
}
