//! Real temporary SQLite admission evidence: inert probes first, then authorized
//! launches. The numbered checks are in
//! `.kiro/specs/gpui-desktop/evals/task-4.3.md`.
use rusqlite::Connection;
use std::sync::Arc;
use tempfile::TempDir;
use vfa_engine::engine::evidence::EvidenceController;
use vfa_engine::engine::profile::{ProfileOwner, ProfilePaths};
use vfa_engine::persistence::operations::OperationJournal;
const OP: &str = "834e9be9-a269-4e7c-a2f8-b613326d36ee";
const SESSION: &str = "27adc352-b625-4c43-9cc6-75b78b8a6159";
const AT: &str = "2026-11-26T10:00:00Z";
fn fixture() -> (TempDir, ProfilePaths, OperationJournal) {
    let temp = tempfile::tempdir().unwrap();
    let paths = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    (temp, paths, journal)
}
#[test]
fn start_sql_failure_never_invokes_probe() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    db.execute_batch("CREATE TRIGGER fail_start BEFORE INSERT ON operation_events BEGIN SELECT RAISE(ABORT, 'fixture'); END;").unwrap();
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    assert!(controller.recover_step(AT).unwrap());
    let mut calls = 0;
    let result = controller.run_probe(OP, AT, || {
        calls += 1;
        outcome(true)
    });
    assert_eq!(calls, 0, "actual SQL failure must prevent action");
    assert!(result.is_err());
}

use serde_json::json;
use vfa_engine::engine::evidence::{AuditStatus, ProbeOutcome, RetryClass, MAX_PENDING_EVENTS};
use vfa_engine::persistence::operations::{
    JournalError, OperationEvent, OperationStatus, RECOVERY_PAGE_SIZE,
};

fn ready(journal: OperationJournal) -> EvidenceController {
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    while !controller.recover_step(AT).unwrap() {}
    assert!(controller.admission_ready());
    controller
}
fn event(id: &str, status: OperationStatus) -> OperationEvent {
    OperationEvent {
        operation_id: id.into(),
        session_id: SESSION.into(),
        operation_kind: "fixture".into(),
        event_kind: "fixture.observed".into(),
        status,
        sequence: 1,
        observed_at: AT.into(),
        payload: json!({"preserved":true}),
    }
}
fn outcome(succeeded: bool) -> ProbeOutcome {
    ProbeOutcome {
        succeeded,
        observed_at: AT.into(),
    }
}
fn rows(db: &Connection) -> i64 {
    db.query_row("SELECT COUNT(*) FROM operation_events", [], |r| r.get(0))
        .unwrap()
}
fn deferred_failure(db: &Connection) {
    db.execute_batch("CREATE TABLE parents(id INTEGER PRIMARY KEY); CREATE TABLE children(id INTEGER REFERENCES parents(id) DEFERRABLE INITIALLY DEFERRED); CREATE TRIGGER fail_commit AFTER INSERT ON operation_events BEGIN INSERT INTO children VALUES(NEW.id); END;").unwrap();
}
#[test]
fn start_commit_failure_never_invokes_probe_or_returns_receipt() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    deferred_failure(&db);
    let mut controller = ready(journal);
    let mut calls = 0;
    assert!(matches!(
        controller.run_probe(OP, AT, || {
            calls += 1;
            outcome(true)
        }),
        Err(JournalError::Sqlite {
            stage: "commit event",
            ..
        })
    ));
    assert_eq!(calls, 0);
    assert_eq!(rows(&db), 0);
    assert!(!controller.admission_ready());
}
#[test]
fn committed_start_visible_before_probe_and_duplicate_id_never_replays() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut calls = 0;
    let observed = controller
        .run_probe(OP, AT, || {
            calls += 1;
            assert_eq!(rows(&db), 1);
            outcome(true)
        })
        .unwrap();
    assert!(observed.succeeded);
    assert!(matches!(observed.audit, AuditStatus::Committed(_)));
    assert_eq!(calls, 1);
    assert!(controller
        .run_probe(OP, AT, || {
            calls += 1;
            outcome(true)
        })
        .is_err());
    assert_eq!(calls, 1);
    assert_eq!(rows(&db), 2);
}
#[test]
fn failed_callback_result_is_not_success() {
    let (_temp, paths, journal) = fixture();
    let mut controller = ready(journal);
    let observed = controller.run_probe(OP, AT, || outcome(false)).unwrap();
    assert!(!observed.succeeded);
    let db = Connection::open(paths.journal()).unwrap();
    let status: String = db
        .query_row("SELECT status FROM operations", [], |r| r.get(0))
        .unwrap();
    assert_eq!(status, "FAILED");
}
#[test]
fn success_and_failed_audit_are_independent_retry_is_identical_and_action_free() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut calls = 0;
    let observed = controller
        .run_probe(OP, AT, || {
            calls += 1;
            db.execute_batch("BEGIN IMMEDIATE;").unwrap();
            outcome(true)
        })
        .unwrap();
    assert!(observed.succeeded);
    assert_eq!(observed.audit, AuditStatus::Failed(RetryClass::Transient));
    assert!(!controller.admission_ready());
    assert_eq!(MAX_PENDING_EVENTS, 1);
    let retained = controller.pending().unwrap().event.clone();
    assert!(controller
        .run_probe("00000000-0000-0000-0000-000000000001", AT, || {
            calls += 1;
            outcome(true)
        })
        .is_err());
    db.execute_batch("ROLLBACK;").unwrap();
    let receipt = controller.retry_pending().unwrap();
    assert_eq!(calls, 1);
    assert!(controller.pending().is_none());
    assert!(controller.admission_ready());
    controller.close().unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    assert_eq!(journal.event(OP, 2).unwrap().unwrap().event, retained);
    assert_eq!(journal.append(retained).unwrap(), receipt);
    assert_eq!(rows(&db), 2);
}
#[test]
fn terminal_sql_and_actual_commit_failures_retain_success_and_stop_permanent_retry() {
    for commit in [false, true] {
        let (_temp, paths, journal) = fixture();
        let db = Connection::open(paths.journal()).unwrap();
        let mut controller = ready(journal);
        let observed=controller.run_probe(OP,AT,||{if commit {deferred_failure(&db)}else{db.execute_batch("CREATE TRIGGER fail_terminal BEFORE INSERT ON operation_events WHEN NEW.sequence=2 BEGIN SELECT RAISE(ABORT,'terminal'); END;").unwrap();}outcome(true)}).unwrap();
        assert!(observed.succeeded);
        assert_eq!(observed.audit, AuditStatus::Failed(RetryClass::Permanent));
        assert_eq!(rows(&db), 1);
        let retained = controller.pending().unwrap().event.clone();
        assert!(controller.retry_pending().is_err());
        assert_eq!(controller.pending().unwrap().retries, 0);
        assert_eq!(controller.pending().unwrap().event, retained);
    }
}
#[test]
fn transient_retries_are_unbounded_and_commit_identical_evidence_after_recovery() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut calls = 0;
    controller
        .run_probe(OP, AT, || {
            calls += 1;
            db.execute_batch("BEGIN IMMEDIATE;").unwrap();
            outcome(true)
        })
        .unwrap();
    let retained = controller.pending().unwrap().event.clone();
    // More failed retries than any fixed budget: each stays transient and pending.
    for attempt in 1..=4 {
        assert!(controller.retry_pending().is_err());
        let pending = controller.pending().unwrap();
        assert_eq!(pending.retry_class, RetryClass::Transient);
        assert_eq!(pending.retries, attempt);
        assert_eq!(pending.event, retained);
        assert_eq!(rows(&db), 1);
        assert!(!controller.admission_ready());
    }
    db.execute_batch("ROLLBACK;").unwrap();
    // Persistence recovered: one retry commits the identical retained event.
    controller.retry_pending().unwrap();
    assert_eq!(rows(&db), 2);
    assert!(controller.pending().is_none());
    assert!(controller.admission_ready());
    assert_eq!(calls, 1, "a retry never re-invokes the probe");
}
#[test]
fn callback_unwind_leaves_unknown_effects_pending_without_fabricated_success() {
    let (_temp, paths, journal) = fixture();
    let mut controller = ready(journal);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        controller.run_probe(OP, AT, || panic!("inert probe panic"))
    }));
    assert!(result.is_err());
    assert!(!controller.admission_ready());
    let pending = controller.pending().unwrap();
    assert_eq!(pending.event.status, OperationStatus::Interrupted);
    assert_eq!(pending.event.payload["effects"], "unknown");
    controller.retry_pending().unwrap();
    let db = Connection::open(paths.journal()).unwrap();
    assert_eq!(rows(&db), 2);
}
#[test]
fn conflicting_retry_is_permanent_and_retains_original_event() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    controller
        .run_probe(OP, AT, || {
            db.execute_batch("BEGIN IMMEDIATE;").unwrap();
            outcome(true)
        })
        .unwrap();
    let retained = controller.pending().unwrap().event.clone();
    db.execute_batch("ROLLBACK;").unwrap();
    // A separate fixture connection injects a competing event and consistent projection.
    db.execute("INSERT INTO operation_events(operation_id,session_id,operation_kind,event_kind,status,sequence,observed_at,payload) VALUES(?1,?2,'inert_probe','probe.observed','FAILED',2,?3,'{}')",rusqlite::params![OP,SESSION,AT]).unwrap();
    db.execute("UPDATE operations SET status='FAILED',sequence=2,payload='{}',last_event_id=2 WHERE operation_id=?1",[OP]).unwrap();
    assert!(matches!(
        controller.retry_pending(),
        Err(JournalError::Conflict { .. })
    ));
    assert_eq!(
        controller.pending().unwrap().retry_class,
        RetryClass::Permanent
    );
    assert_eq!(controller.pending().unwrap().event, retained);
    assert!(controller.retry_pending().is_err());
    assert_eq!(rows(&db), 2);
}
#[test]
fn recovery_keyset_is_bounded_and_preserves_terminal_and_prior_events() {
    let (_temp, paths, journal) = fixture();
    for i in 1..=RECOVERY_PAGE_SIZE + 3 {
        let id = format!("00000000-0000-0000-0000-{i:012x}");
        journal
            .append(event(
                &id,
                if i == 2 {
                    OperationStatus::Succeeded
                } else {
                    OperationStatus::Running
                },
            ))
            .unwrap();
    }
    assert_eq!(
        journal.recovery_page(None).unwrap().len(),
        RECOVERY_PAGE_SIZE
    );
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    assert!(!controller.admission_ready());
    assert!(!controller.recover_step(AT).unwrap());
    assert!(!controller.recover_step(AT).unwrap());
    assert!(controller.recover_step(AT).unwrap());
    assert!(controller.recover_step(AT).unwrap());
    let db = Connection::open(paths.journal()).unwrap();
    assert_eq!(rows(&db), (2 * (RECOVERY_PAGE_SIZE + 3) - 1) as i64);
    let interrupted: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM operations WHERE status='INTERRUPTED'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(interrupted, (RECOVERY_PAGE_SIZE + 2) as i64);
    let preserved: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM operation_events WHERE sequence=1 AND payload=?1",
            [r#"{"preserved":true}"#],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(preserved, (RECOVERY_PAGE_SIZE + 3) as i64);
}
#[test]
fn corrupt_unknown_and_orphaned_rows_fail_recovery_closed() {
    for mutation in [
        "PRAGMA ignore_check_constraints=ON; UPDATE operations SET status='FUTURE';",
        "DELETE FROM operations;",
        "UPDATE operations SET payload='{}';",
    ] {
        let (_temp, paths, journal) = fixture();
        journal.append(event(OP, OperationStatus::Running)).unwrap();
        let db = Connection::open(paths.journal()).unwrap();
        db.execute_batch(mutation).unwrap();
        let mut controller = EvidenceController::new(journal, SESSION).unwrap();
        assert!(controller.recover_step(AT).is_err());
        assert!(!controller.admission_ready());
        assert_eq!(rows(&db), 1);
    }
}

#[test]
fn shared_profile_owner_cannot_create_two_live_controllers() {
    let temp = tempfile::tempdir().unwrap();
    let paths = ProfilePaths::resolve(Some(&temp.path().join("profile"))).unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let first = OperationJournal::open(owner.clone()).unwrap();
    let mut first = ready(first);
    let panic_once = || panic!("leave first controller live with pending evidence");
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        first.run_probe(OP, AT, panic_once)
    }));
    assert!(result.is_err());
    let second = OperationJournal::open(owner.clone()).unwrap();
    assert!(EvidenceController::new(second, SESSION).is_err());
    assert!(first.pending().is_some());
    first.close().unwrap();
    let third = OperationJournal::open(owner).unwrap();
    let third = ready(third);
    assert!(third.admission_ready());
}

#[test]
fn recovery_child() {
    let Some(root) = std::env::var_os("VFA_EVIDENCE_CHILD_ROOT") else {
        return;
    };
    let paths = ProfilePaths::resolve(Some(std::path::Path::new(&root))).unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    journal.append(event(OP, OperationStatus::Running)).unwrap();
    journal
        .append(event(
            "00000000-0000-0000-0000-000000000001",
            OperationStatus::Succeeded,
        ))
        .unwrap();
    std::fs::write(
        std::env::var_os("VFA_EVIDENCE_CHILD_READY").unwrap(),
        b"committed",
    )
    .unwrap();
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    journal.close().unwrap();
}

#[test]
fn live_process_cannot_be_recovered_and_owner_death_allows_unknown_recovery() {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("profile");
    let ready_file = temp.path().join("ready");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "recovery_child",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("VFA_EVIDENCE_CHILD_ROOT", &root)
        .env("VFA_EVIDENCE_CHILD_READY", &ready_file)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    struct Reap(std::process::Child);
    impl Drop for Reap {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let deadline = Instant::now() + Duration::from_secs(15);
    while !ready_file.exists() {
        if child.try_wait().unwrap().is_some() || Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("child did not commit fixture");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut child = Reap(child);
    let paths = ProfilePaths::resolve(Some(&root)).unwrap();
    assert!(matches!(
        ProfileOwner::acquire(paths.clone()),
        Err(vfa_engine::engine::profile::ProfileError::Busy { .. })
    ));
    let db = Connection::open(paths.journal()).unwrap();
    assert_eq!(rows(&db), 2);
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths.clone()).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    let controller = ready(journal);
    let (status, payload): (String, String) = db
        .query_row(
            "SELECT status,payload FROM operations WHERE operation_id=?1",
            [OP],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(status, "INTERRUPTED");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&payload).unwrap()["effects"],
        "unknown"
    );
    assert_eq!(rows(&db), 3);
    controller.close().unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let controller = ready(OperationJournal::open(owner).unwrap());
    assert_eq!(rows(&db), 3);
    controller.close().unwrap();
}

#[test]
fn failed_recovery_is_retained_and_identical_retry_does_not_recover_twice() {
    let (_temp, paths, journal) = fixture();
    journal.append(event(OP, OperationStatus::Running)).unwrap();
    let db = Connection::open(paths.journal()).unwrap();
    db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    assert!(controller.recover_step(AT).is_err());
    let retained = controller.pending().unwrap().event.clone();
    assert_eq!(retained.status, OperationStatus::Interrupted);
    assert!(!controller.admission_ready());
    db.execute_batch("ROLLBACK;").unwrap();
    let receipt = controller.retry_pending().unwrap();
    while !controller.recover_step(AT).unwrap() {}
    assert_eq!(rows(&db), 2);
    controller.close().unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    assert_eq!(journal.append(retained).unwrap(), receipt);
    assert_eq!(rows(&db), 2);
}

#[test]
fn unrecovered_controller_and_invalid_inputs_do_not_call_probe() {
    let (_temp, paths, journal) = fixture();
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    let mut calls = 0;
    assert!(controller
        .run_probe(OP, AT, || {
            calls += 1;
            outcome(true)
        })
        .is_err());
    assert!(controller.recover_step(AT).unwrap());
    for (id, at) in [("bad-id", AT), (OP, "bad-time")] {
        assert!(controller
            .run_probe(id, at, || {
                calls += 1;
                outcome(true)
            })
            .is_err());
    }
    assert_eq!(calls, 0);
    let db = Connection::open(paths.journal()).unwrap();
    assert_eq!(rows(&db), 0);
}

const BLOCKED: &str = "close and reopen required";

#[test]
fn review_regression_transient_start_failure_commits_nothing_and_keeps_admission_open() {
    use vfa_engine::engine::evidence::retry_class;
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut calls = 0;
    // A competing writer holds the write lock past the busy timeout.
    db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let error = controller
        .run_probe(OP, AT, || {
            calls += 1;
            outcome(true)
        })
        .unwrap_err();
    assert!(
        matches!(
            error,
            JournalError::Sqlite {
                stage: "begin event",
                ..
            }
        ),
        "{error}"
    );
    assert_eq!(retry_class(&error), RetryClass::Transient);
    db.execute_batch("ROLLBACK;").unwrap();
    assert_eq!(calls, 0);
    assert_eq!(rows(&db), 0, "a transient start failure commits nothing");
    assert!(controller.pending().is_none());
    assert!(controller.admission_ready());
    // Nothing was persisted, so the same identity is still unused.
    let observed = controller
        .run_probe(OP, AT, || {
            calls += 1;
            outcome(true)
        })
        .unwrap();
    assert!(matches!(observed.audit, AuditStatus::Committed(_)));
    assert_eq!(calls, 1);
    assert_eq!(rows(&db), 2);
}

#[test]
fn review_regression_transient_read_failures_do_not_block_the_controller() {
    use vfa_engine::engine::evidence::retry_class;
    let (_temp, paths, journal) = fixture();
    journal.append(event(OP, OperationStatus::Running)).unwrap();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    // An exclusive lock blocks readers too: the recovery page read fails busy.
    db.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let error = controller.recover_step(AT).unwrap_err();
    assert_eq!(retry_class(&error), RetryClass::Transient, "{error}");
    db.execute_batch("ROLLBACK;").unwrap();
    assert!(controller.pending().is_none());
    // The cursor did not move, so recovery resumes and classifies the record.
    while !controller.recover_step(AT).unwrap() {}
    assert!(controller.admission_ready());
    assert_eq!(rows(&db), 2);
    // The identity lookup before a start is a read as well.
    let id = "00000000-0000-0000-0000-000000000002";
    let mut calls = 0;
    db.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let error = controller
        .run_probe(id, AT, || {
            calls += 1;
            outcome(true)
        })
        .unwrap_err();
    assert_eq!(retry_class(&error), RetryClass::Transient, "{error}");
    db.execute_batch("ROLLBACK;").unwrap();
    assert_eq!(calls, 0);
    assert!(controller.admission_ready());
    controller
        .run_probe(id, AT, || {
            calls += 1;
            outcome(true)
        })
        .unwrap();
    assert_eq!(calls, 1);
    assert_eq!(rows(&db), 4);
}

#[test]
fn review_regression_permanent_failure_blocks_with_its_own_message() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    deferred_failure(&db);
    let mut controller = ready(journal);
    assert!(controller.run_probe(OP, AT, || outcome(true)).is_err());
    assert!(controller.pending().is_none());
    assert!(!controller.admission_ready());
    for error in [
        controller.recover_step(AT).unwrap_err(),
        controller.retry_pending().unwrap_err(),
        controller.run_probe(OP, AT, || outcome(true)).unwrap_err(),
    ] {
        let message = error.to_string();
        assert!(message.contains(BLOCKED), "{message}");
        assert!(!message.contains("unresolved evidence"), "{message}");
        assert!(!message.contains("no pending evidence"), "{message}");
    }
    assert_eq!(rows(&db), 0);
}

#[test]
fn review_regression_exhausted_recovery_sequence_blocks_instead_of_repeating() {
    let (_temp, paths, journal) = fixture();
    journal.append(event(OP, OperationStatus::Running)).unwrap();
    let db = Connection::open(paths.journal()).unwrap();
    // Only a raw edit reaches this: append enforces sequence == previous + 1.
    db.execute_batch(
        "UPDATE operation_events SET sequence=9223372036854775807;
         UPDATE operations SET sequence=9223372036854775807;",
    )
    .unwrap();
    let mut controller = EvidenceController::new(journal, SESSION).unwrap();
    let first = controller.recover_step(AT).unwrap_err().to_string();
    assert!(first.contains("recovery sequence exhausted"), "{first}");
    let second = controller.recover_step(AT).unwrap_err().to_string();
    assert!(second.contains(BLOCKED), "{second}");
    assert!(controller.pending().is_none());
    assert!(!controller.admission_ready());
    assert_eq!(rows(&db), 1);
}

#[test]
fn review_regression_terminal_evidence_carries_the_probe_observation_time() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let stored = |id: &str, sequence: i64| -> (String, String, serde_json::Value) {
        let (status, at, payload): (String, String, String) = db
            .query_row(
                "SELECT status, observed_at, payload FROM operation_events
                 WHERE operation_id = ?1 AND sequence = ?2",
                rusqlite::params![id, sequence],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        (status, at, serde_json::from_str(&payload).unwrap())
    };
    // The probe ran for five minutes; any offset is canonicalized to UTC.
    let observed = controller
        .run_probe(OP, AT, || ProbeOutcome {
            succeeded: true,
            observed_at: "2026-11-26T11:05:00+01:00".into(),
        })
        .unwrap();
    assert!(matches!(observed.audit, AuditStatus::Committed(_)));
    assert_eq!(stored(OP, 1).1, AT);
    let (status, at, payload) = stored(OP, 2);
    assert_eq!(status, "SUCCEEDED");
    assert_eq!(at, "2026-11-26T10:05:00Z");
    assert_eq!(
        payload,
        json!({"effects":"inert_probe_only", "succeeded":true})
    );
    // A malformed time, or one before admission, cannot be stored as the
    // observation: the known outcome keeps the admission time and says so.
    for (id, bad) in [
        ("00000000-0000-0000-0000-000000000003", "not a time"),
        (
            "00000000-0000-0000-0000-000000000004",
            "2026-11-26T09:59:59Z",
        ),
    ] {
        controller
            .run_probe(id, AT, || ProbeOutcome {
                succeeded: false,
                observed_at: bad.into(),
            })
            .unwrap();
        let (status, at, payload) = stored(id, 2);
        assert_eq!(status, "FAILED");
        assert_eq!(at, AT, "{bad}");
        assert_eq!(payload["succeeded"], false);
        assert_eq!(payload["observation_time"], "rejected_admission_time_kept");
    }
    assert!(controller.admission_ready());
}

// ── Authorized launches ──────────────────────────────────────────────────

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::Value;
use vfa_engine::engine::evidence::{ActionEnd, ActionRecord, EvidenceState};
use vfa_engine::engine::execution_manifest::{HelperOperation, EXPORTER};
use vfa_engine::engine::helper_runtime::{HelperSearch, HelperSettings};
use vfa_engine::engine::operations::{ProcessFacts, ProcessTerminal};
#[cfg(windows)]
use vfa_engine::engine::session::NativeFileId;
use vfa_engine::engine::session::SourceSession;
use vfa_engine::engine::trust::{AuthorizedLaunch, TrustLedger, TrustRefusal};
use vfa_engine::persistence::operations::MAX_PAYLOAD_BYTES;
use vfa_engine::security::redact::redact_secrets;
use vfa_engine::subprocess::bounded::StreamStats;

#[path = "support/fixture_dir.rs"]
mod fixture_dir;

const OTHER: &str = "00000000-0000-0000-0000-0000000000aa";
const LATER: &str = "2026-11-26T10:05:00Z";

fn helper() -> &'static Path {
    static HELPER: OnceLock<PathBuf> = OnceLock::new();
    HELPER.get_or_init(|| {
        fixture_dir::compiled_helper(
            "output-budget",
            "output-helper",
            "vfa_output_helper",
            include_str!("support/process_helper.rs"),
        )
    })
}

fn write(file: &Path, text: &str) {
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// A checkout whose exporter is started by the test helper in Node's place. The
/// helper is too small for a real Node, so its listing is incomplete and each
/// trust covers one launch.
struct Checkout {
    temp: TempDir,
    root: PathBuf,
    session: SourceSession,
    ledger: TrustLedger,
}

impl Checkout {
    fn new() -> Self {
        Self::at("checkout")
    }

    fn at(directory: &str) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join(directory);
        let package = json!({
            "name": "@raishin/vanguard-frontier-agentic",
            "scripts": {script(): "node one.mjs"},
        })
        .to_string();
        for (file, text) in [
            ("package.json", package.as_str()),
            ("package-lock.json", "{}"),
            ("one.mjs", ""),
            (EXPORTER, ""),
            ("catalog/agents.json", "[]"),
        ] {
            write(&root.join(file), text);
        }
        let mut session = SourceSession::new();
        session.select(&root).unwrap();
        Self {
            temp,
            root: std::fs::canonicalize(root).unwrap(),
            session,
            ledger: TrustLedger::new(),
        }
    }

    /// Trust and authorize an export preview. `options` are the helper's mode and
    /// its arguments when this is started.
    fn launch(&mut self, options: &[&str]) -> AuthorizedLaunch {
        let settings = HelperSettings {
            node: Some(helper().into()),
            ..HelperSettings::default()
        };
        let search = HelperSearch::new(None);
        self.authorize(&HelperOperation::ExportPreview, options, &search, &settings)
    }

    fn authorize(
        &mut self,
        operation: &HelperOperation,
        options: &[&str],
        search: &HelperSearch,
        settings: &HelperSettings,
    ) -> AuthorizedLaunch {
        match self
            .ledger
            .review(&self.session, operation, search, settings)
        {
            Err(TrustRefusal::TrustRequired(prompt)) => {
                self.ledger.approve(&self.session, *prompt).unwrap();
            }
            other => panic!("expected a trust question, got {other:?}"),
        }
        let options = options.iter().map(OsString::from).collect();
        let environment = std::env::vars_os();
        self.ledger
            .authorize(
                &self.session,
                operation,
                options,
                search,
                settings,
                environment,
            )
            .unwrap()
    }

    fn record(&mut self, options: &[&str]) -> ActionRecord {
        ActionRecord::launch(&self.launch(options)).unwrap()
    }

    /// The checkout's native identity as the record writes it.
    fn native_id(&self) -> String {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            let found = std::fs::metadata(&self.root).unwrap();
            format!("unix:{:x}:{:x}", found.dev(), found.ino())
        }
        #[cfg(windows)]
        match self
            .session
            .snapshot()
            .unwrap()
            .context()
            .source()
            .native_id()
        {
            NativeFileId::Windows { volume, file } => format!("windows:{volume:x}:{file:x}"),
            other => panic!("a Windows identity, got {other:?}"),
        }
    }
}

/// Shaped like a credential, and made up here.
fn token() -> String {
    format!("ghp_{}", "a".repeat(36))
}

/// The one package script of a [`Checkout`].
fn script() -> String {
    format!("one:{}", token())
}

/// The directories of an ordinary checkout. As one text they look like base64.
const DEEP: &str = "Users/someone/Documents/Projects/Clients/Example";

/// A canonical path in the form in which Node is given a script.
fn plain(path: &Path) -> String {
    let path = path.to_str().unwrap();
    path.strip_prefix(r"\\?\").unwrap_or(path).to_owned()
}

fn exited(code: i32) -> ActionEnd {
    ActionEnd::Process {
        terminal: ProcessTerminal::Exited { code: Some(code) },
        facts: Some(ProcessFacts {
            exit_code: Some(code),
            stop_reason: None,
            root_wait_observed: true,
            root_reaped: true,
            descendant_cleanup_verified: false,
            io_error: None,
            protocol_error: None,
            stdout: StreamStats::default(),
            stderr: StreamStats::default(),
        }),
        cancellation_requested: false,
    }
}

/// Status, event kind and payload of one stored event.
fn stored(db: &Connection, id: &str, sequence: i64) -> (String, String, Value) {
    let (status, kind, payload): (String, String, String) = db
        .query_row(
            "SELECT status, event_kind, payload FROM operation_events
             WHERE operation_id = ?1 AND sequence = ?2",
            rusqlite::params![id, sequence],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    (status, kind, serde_json::from_str(&payload).unwrap())
}

/// The journal file as it is on disk, for what must not be anywhere in it.
fn database(paths: &ProfilePaths) -> String {
    String::from_utf8_lossy(&std::fs::read(paths.journal()).unwrap()).into_owned()
}

// Check 1.
#[test]
fn a_start_that_cannot_be_saved_gives_no_admission() {
    let mut checkout = Checkout::new();
    let record = checkout.record(&["exit", "0"]);
    // Nothing was written after a lock, so the same operation can be tried again.
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    assert!(controller.admit(OP, AT, &record).is_err());
    db.execute_batch("ROLLBACK;").unwrap();
    assert_eq!(rows(&db), 0);
    assert_eq!(controller.state(), EvidenceState::Ready);
    let admission = controller.admit(OP, AT, &record).unwrap();
    assert_eq!((admission.start().sequence, rows(&db)), (1, 1));

    // After any other failure, everything is refused until the journal is reopened.
    for commit in [false, true] {
        let (_temp, paths, journal) = fixture();
        let db = Connection::open(paths.journal()).unwrap();
        if commit {
            deferred_failure(&db);
        } else {
            db.execute_batch("CREATE TRIGGER fail BEFORE INSERT ON operation_events BEGIN SELECT RAISE(ABORT, 'refused'); END;").unwrap();
        }
        let mut controller = ready(journal);
        let error = controller.admit(OP, AT, &record).unwrap_err().to_string();
        assert_eq!(rows(&db), 0);
        assert_eq!(
            controller.state(),
            EvidenceState::Blocked {
                reason: Some(error)
            }
        );
        db.execute_batch(if commit {
            "DROP TRIGGER fail_commit;"
        } else {
            "DROP TRIGGER fail;"
        })
        .unwrap();
        let again = controller.admit(OP, AT, &record).unwrap_err();
        assert!(again.to_string().contains(BLOCKED), "{again}");
        controller.close().unwrap();
        let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
        let mut reopened = ready(OperationJournal::open(owner).unwrap());
        let _admission = reopened.admit(OP, AT, &record).unwrap();
    }
}

// Check 2.
#[test]
fn a_start_says_what_was_authorized() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut checkout = Checkout::new();
    let launch = checkout.launch(&["--platform", "claude-code"]);
    let revision = launch.manifest().revision().to_owned();
    let record = ActionRecord::launch(&launch).unwrap();
    let admission = controller.admit(OP, AT, &record).unwrap();
    let source = json!({
        "root": checkout.root.to_str().unwrap(),
        "native_id": checkout.native_id(),
    });
    assert_eq!(
        stored(&db, OP, 1),
        (
            "RUNNING".into(),
            "action.started".into(),
            json!({
                "action": {
                    "operation": "preview an export",
                    "program": std::fs::canonicalize(helper()).unwrap().to_str().unwrap(),
                    "script": plain(&checkout.root.join(EXPORTER)),
                    "arguments": ["--plan-json", "--platform", "claude-code"],
                    "source": source,
                    "authorization": {"trust_revision": revision, "scope": "one_launch"},
                },
                "effects": "none_verified",
            })
        )
    );
    let _ = controller.finish(admission, &exited(0), AT).unwrap();

    // A program that is as large as a whole Node, so that an export's listing is
    // complete. npm reads settings that are not listed, so a script's never is.
    let bin = checkout.temp.path().join("bin");
    let node = bin.join(format!("node{}", std::env::consts::EXE_SUFFIX));
    let npm = checkout.temp.path().join("npm-cli.js");
    let plan = checkout.temp.path().join(DEEP).join("plan.json");
    std::fs::create_dir(&bin).unwrap();
    std::fs::write(&npm, "").unwrap();
    std::fs::File::create_new(&node)
        .and_then(|file| file.set_len(16 * 1024 * 1024))
        .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let search = HelperSearch::new(Some(bin.into_os_string()));
    let settings = HelperSettings {
        npm_cli: Some(npm.clone()),
        ..HelperSettings::default()
    };
    let plan = plan.to_str().unwrap();
    for (id, operation, options, kind, action, script, arguments, scope) in [
        (
            OTHER,
            HelperOperation::PackageScript(script()),
            vec![],
            "package_script",
            "run the package script one:[REDACTED]",
            std::fs::canonicalize(npm).unwrap(),
            vec!["run", "one:[REDACTED]"],
            "one_launch",
        ),
        (
            "00000000-0000-0000-0000-0000000000bb",
            HelperOperation::ExportApply,
            vec![plan],
            "export_apply",
            "apply an export",
            checkout.root.join(EXPORTER),
            vec!["--apply-plan", plan],
            "revision",
        ),
    ] {
        let launch = checkout.authorize(&operation, &options, &search, &settings);
        let revision = launch.manifest().revision().to_owned();
        let record = ActionRecord::launch(&launch).unwrap();
        let admission = controller.admit(id, AT, &record).unwrap();
        assert_eq!(
            stored(&db, id, 1).2["action"],
            json!({
                "operation": action,
                "program": std::fs::canonicalize(&node).unwrap().to_str().unwrap(),
                "script": plain(&script),
                "arguments": arguments,
                "source": source,
                "authorization": {"trust_revision": revision, "scope": scope},
            })
        );
        let stored_kind: String = db
            .query_row(
                "SELECT operation_kind FROM operations WHERE operation_id = ?1",
                [id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_kind, kind);
        let _ = controller.finish(admission, &exited(0), AT).unwrap();
    }
}

// Check 3.
#[test]
fn the_end_and_a_restart_repeat_what_the_action_was() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut checkout = Checkout::new();
    let record = checkout.record(&["exit", "0"]);
    let admission = controller.admit(OP, AT, &record).unwrap();
    let observed = controller.finish(admission, &exited(7), LATER).unwrap();
    assert_eq!(observed.status, OperationStatus::Failed);
    let action = stored(&db, OP, 1).2["action"].clone();
    let (status, kind, end) = stored(&db, OP, 2);
    assert_eq!(
        (status.as_str(), kind.as_str()),
        ("FAILED", "action.finished")
    );
    assert_eq!(end["action"], action);
    assert_eq!(end["effects"], "unknown");
    assert_eq!(end["end"], "exited");
    assert_eq!(end["cancellation_requested"], false);
    assert_eq!(end["process"]["exit_code"], 7);

    // Closing with the action still admitted is a crash as far as the journal knows.
    let admission = controller.admit(OTHER, AT, &record).unwrap();
    controller.close().unwrap();
    drop(admission);
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let controller = ready(OperationJournal::open(owner).unwrap());
    let (status, kind, restart) = stored(&db, OTHER, 2);
    assert_eq!(
        (status.as_str(), kind.as_str()),
        ("INTERRUPTED", "restart.interrupted")
    );
    assert_eq!(restart["action"], action);
    assert_eq!(restart["effects"], "unknown");
    assert_eq!(restart["previous_session"], SESSION);
    assert_eq!(
        stored(&db, OP, 2).0,
        "FAILED",
        "an ended action is left as it is"
    );
    controller.close().unwrap();
}

// Check 4.
#[test]
fn private_and_invisible_text_stays_out_and_ordinary_paths_stay_whole() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut checkout = Checkout::at(DEEP);
    assert_eq!(redact_secrets(DEEP), "[REDACTED]", "or this shows nothing");
    let token = token();
    let split = token.replacen("aaaa", "aaaa\u{200b}", 1);
    let colored = token.replacen("aaaa", "aaaa\u{1b}[0m", 1);
    let target = checkout.root.join("platform-service");
    let target = target.to_str().unwrap();
    let inline = format!("--repo={target}");
    let record = checkout.record(&[
        &format!("--token={token}"),
        &split,
        &colored,
        "--repo",
        target,
        &inline,
        "one\nline\u{200b}end",
        "\u{1b}[31mred",
        "plain",
    ]);
    let admission = controller.admit(OP, AT, &record).unwrap();
    let _ = controller.finish(admission, &exited(0), AT).unwrap();
    for sequence in [1, 2] {
        let action = &stored(&db, OP, sequence).2["action"];
        assert_eq!(action["source"]["root"], checkout.root.to_str().unwrap());
        assert_eq!(action["script"], plain(&checkout.root.join(EXPORTER)));
        assert_eq!(
            action["arguments"],
            json!([
                "--plan-json",
                "--token=[REDACTED]",
                "[REDACTED]",
                "[REDACTED]",
                "--repo",
                target,
                inline,
                "one\u{fffd}line\u{fffd}end",
                "[REDACTED]",
                "plain"
            ])
        );
    }

    // A credential is taken out of a path too. The native ID still says which one.
    let mut checkout = Checkout::at(&format!("{token}/{split}/checkout"));
    let record = checkout.record(&["exit", "0"]);
    let admission = controller.admit(OTHER, AT, &record).unwrap();
    let _ = controller.finish(admission, &exited(0), AT).unwrap();
    let action = &stored(&db, OTHER, 1).2["action"];
    let root = action["source"]["root"].as_str().unwrap();
    assert!(
        Path::new(root).ends_with("[REDACTED]/[REDACTED]/checkout"),
        "{root}"
    );
    assert_eq!(action["source"]["native_id"], checkout.native_id());
    controller.close().unwrap();
    let database = database(&paths);
    assert!(database.contains("[REDACTED]"));
    assert!(!database.contains(&token[..8]));
}

// Check 4: whatever stands after a list that is too long to keep.
#[test]
fn a_long_list_of_agents_hides_no_later_option() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut checkout = Checkout::at(DEEP);
    let list = |count: usize| {
        let agents: Vec<_> = (0..count)
            .map(|agent| format!("cloud-platform-operator-{agent}-agent"))
            .collect();
        agents.join(",")
    };
    let target = checkout.root.to_str().unwrap().to_owned();
    for (id, count) in [(OP, 100), (OTHER, 1000)] {
        let agents = list(count);
        let options = [
            "--agents",
            &agents,
            "--platform",
            "claude-code",
            "--repo",
            &target,
        ];
        let record = checkout.record(&options);
        let admission = controller.admit(id, AT, &record).unwrap();
        let _ = controller.finish(admission, &exited(0), AT).unwrap();
        let action = &stored(&db, id, 1).2["action"];
        assert_eq!(action.get("arguments_omitted"), None);
        let kept = action["arguments"].as_array().unwrap();
        let mut whole = json!(["--plan-json"]);
        whole
            .as_array_mut()
            .unwrap()
            .extend(options.map(Value::from));
        if count == 1000 {
            let start = kept[2]["start"].as_str().unwrap();
            assert!(start.len() > 900 && agents.starts_with(start), "{start}");
            whole[2] = json!({"start": start, "bytes": agents.len()});
        }
        assert_eq!(action["arguments"], whole);
    }
    controller.close().unwrap();
}

// Check 4: the bound holds for text that takes several bytes in JSON.
#[test]
fn a_long_option_list_is_cut_at_the_end_and_says_so() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut checkout = Checkout::new();
    let option = "\"\\\u{7}Ω".repeat(20);
    let options = vec![option.as_str(); 500];
    let record = checkout.record(&options);
    let admission = controller.admit(OP, AT, &record).unwrap();
    let observed = controller.finish(admission, &exited(0), AT).unwrap();
    assert!(matches!(observed.audit, AuditStatus::Committed(_)));
    let action = &stored(&db, OP, 1).2["action"];
    let kept = action["arguments"].as_array().unwrap();
    assert!(kept.len() > 10, "{}", kept.len());
    assert_eq!(kept[0], "--plan-json");
    assert!(kept[1..]
        .iter()
        .all(|kept| *kept == option.replace('\u{7}', "\u{fffd}")));
    // The flag that the engine adds is one more than the options given here.
    assert_eq!(
        action["arguments_omitted"].as_u64().unwrap() as usize + kept.len(),
        options.len() + 1
    );
    let admission = controller.admit(OTHER, AT, &record).unwrap();
    controller.close().unwrap();
    drop(admission);
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let controller = ready(OperationJournal::open(owner).unwrap());
    assert_eq!(&stored(&db, OTHER, 2).2["action"], action);
    let longest: i64 = db
        .query_row(
            "SELECT MAX(LENGTH(CAST(payload AS BLOB))) FROM operation_events",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(longest as usize <= MAX_PAYLOAD_BYTES, "{longest}");
    controller.close().unwrap();
}

// Check 5.
#[test]
fn a_running_action_admits_nothing_else_and_a_lost_one_ends_interrupted() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let mut checkout = Checkout::new();
    let record = checkout.record(&["exit", "0"]);
    let admission = controller.admit(OP, AT, &record).unwrap();
    assert!(controller.pending().is_none(), "its end is not known yet");
    assert!(!controller.admission_ready());
    assert_eq!(
        controller.state(),
        EvidenceState::Recording {
            operation_id: OP.into()
        }
    );
    assert!(controller.admit(OTHER, AT, &record).is_err());
    assert!(controller.run_probe(OTHER, AT, || outcome(true)).is_err());
    assert!(controller.recover_step(AT).is_err());
    assert!(controller.retry_pending().is_err());
    assert_eq!(rows(&db), 1);

    drop(admission);
    let pending = controller.pending().unwrap();
    assert_eq!(pending.event.status, OperationStatus::Interrupted);
    assert_eq!(pending.retries, 0, "a refused retry is not an attempt");
    assert!(matches!(
        controller.state(),
        EvidenceState::Unsaved {
            status: OperationStatus::Interrupted,
            retry: RetryClass::Transient,
            reason: None,
            ..
        }
    ));
    controller.retry_pending().unwrap();
    let (status, kind, payload) = stored(&db, OP, 2);
    assert_eq!(
        (status.as_str(), kind.as_str()),
        ("INTERRUPTED", "action.finished")
    );
    assert_eq!(payload["effects"], "unknown");
    assert_eq!(payload["end"], "not_observed");
    assert_eq!(payload["action"], stored(&db, OP, 1).2["action"]);
    assert_eq!(controller.state(), EvidenceState::Ready);
}

// Check 5: an admission is for one controller and one action.
#[test]
fn an_admission_from_another_controller_records_nothing_here() {
    let mut checkout = Checkout::new();
    let record = checkout.record(&["exit", "0"]);
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let (_other_temp, _, other) = fixture();
    let foreign = ready(other).admit(OP, AT, &record).unwrap();
    assert!(controller.finish(foreign, &exited(0), AT).is_err());
    let own = controller.admit(OP, AT, &record).unwrap();
    let (_third_temp, _, third) = fixture();
    let foreign = ready(third).admit(OP, AT, &record).unwrap();
    assert!(controller.finish(foreign, &exited(0), AT).is_err());
    assert_eq!(rows(&db), 1);
    let observed = controller.finish(own, &exited(0), AT).unwrap();
    assert_eq!(observed.status, OperationStatus::Succeeded);
    assert_eq!(rows(&db), 2);
}

// Check 6.
#[test]
fn a_known_success_survives_a_failed_save_and_its_retry_is_identical() {
    let mut checkout = Checkout::new();
    let record = checkout.record(&["exit", "0"]);
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let mut controller = ready(journal);
    let admission = controller.admit(OP, AT, &record).unwrap();
    db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let observed = controller.finish(admission, &exited(0), LATER).unwrap();
    assert_eq!(observed.status, OperationStatus::Succeeded);
    assert_eq!(observed.audit, AuditStatus::Failed(RetryClass::Transient));
    assert!(controller.admit(OTHER, AT, &record).is_err());
    let retained = controller.pending().unwrap().event.clone();
    assert_eq!(retained.status, OperationStatus::Succeeded);
    assert_eq!(retained.observed_at, LATER);
    assert!(controller.retry_pending().is_err());
    let EvidenceState::Unsaved {
        operation_id,
        status: OperationStatus::Succeeded,
        retry: RetryClass::Transient,
        retries: 1,
        reason: Some(reason),
    } = controller.state()
    else {
        panic!("{:?}", controller.state());
    };
    assert_eq!(operation_id, OP);
    assert!(reason.contains("database is locked"), "{reason}");
    db.execute_batch("ROLLBACK;").unwrap();
    let receipt = controller.retry_pending().unwrap();
    assert_eq!((receipt.sequence, rows(&db)), (2, 2));
    assert_eq!(stored(&db, OP, 2).0, "SUCCEEDED");
    assert_eq!(controller.state(), EvidenceState::Ready);
    controller.close().unwrap();
    let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
    let journal = OperationJournal::open(owner).unwrap();
    assert_eq!(journal.append(retained).unwrap(), receipt);
    assert_eq!(rows(&db), 2);
}

// Check 7.
#[test]
fn the_journal_keeps_one_outcome_per_operation() {
    use OperationStatus::{
        Cancelled, Cancelling, Failed, Interrupted, Queued, Running, Succeeded, TimedOut,
    };
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let ends = [Succeeded, Failed, Cancelled, TimedOut, Interrupted];
    for (index, end) in ends.into_iter().enumerate() {
        let id = format!("00000000-0000-0000-0000-{:012x}", index + 1);
        let at = |sequence, status| OperationEvent {
            sequence,
            ..event(&id, status)
        };
        journal.append(at(1, Running)).unwrap();
        let receipt = journal.append(at(2, end)).unwrap();
        for next in [Queued, Running, Cancelling].into_iter().chain(ends) {
            if next != end {
                let refused = journal.append(at(3, next)).unwrap_err();
                assert!(
                    matches!(&refused, JournalError::InvalidData(text) if text.contains("keeps its status")),
                    "{end:?} to {next:?}: {refused}"
                );
            }
        }
        assert_eq!(rows(&db) as usize, 3 * index + 2);
        journal.append(at(3, end)).unwrap();
        assert_eq!(journal.append(at(2, end)).unwrap(), receipt);
        assert_eq!(rows(&db) as usize, 3 * index + 3);
    }
}

// ── Through the engine host ──────────────────────────────────────────────

use std::future::Future;
use std::time::Duration;

use vfa_engine::engine::contracts::{
    AuditPersistenceStatus, EngineError, ReportCompletion, ReportOutcome, ShutdownChoice,
};
use vfa_engine::engine::operations::ProcessOutput;
use vfa_engine::engine::runtime::{EngineClient, EngineHost, ReportTicket};
use vfa_engine::engine::session::OperationId;
use vfa_engine::subprocess::bounded::OutputProtocol;

type Started = Result<(ReportTicket, ProcessOutput), EngineError>;

impl Checkout {
    /// Register an operation, then trust, authorize and start its launch.
    fn start(&mut self, client: &EngineClient, options: &[&str]) -> (OperationId, Started) {
        let operation = self.session.register_operation().unwrap();
        let launch = self.launch(options);
        (operation, start(client, operation, launch))
    }

    /// What the helper's `output-marker` leaves in its directory.
    fn marker(&self) -> PathBuf {
        self.root.join("must-not-launch")
    }
}

fn start(client: &EngineClient, operation: OperationId, launch: AuthorizedLaunch) -> Started {
    client.start_authorized(
        operation,
        launch,
        Duration::from_secs(60),
        OutputProtocol::Text,
    )
}

/// A hang fails instead of stalling.
async fn within<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(15), future)
        .await
        .expect("a bounded event")
}

async fn until(client: &EngineClient, wanted: impl Fn(&EvidenceState) -> bool) {
    let mut feed = client.evidence_changes();
    within(async { while !wanted(&feed.next().await.expect("the journal is open")) {} }).await;
}

fn is_success(outcome: &ReportOutcome) -> bool {
    matches!(
        outcome.completion,
        ReportCompletion::Process {
            terminal: ProcessTerminal::Exited { code: Some(0) },
            ..
        }
    )
}

/// Why the launch of an admitted request was refused.
fn refused(outcome: &ReportOutcome) -> &str {
    match &outcome.completion {
        ReportCompletion::Failed(EngineError::StartNotRecorded(reason)) => reason,
        other => panic!("expected a refused start, got {other:?}"),
    }
}

// Checks 1 and 2.
#[tokio::test]
async fn a_host_starts_nothing_before_its_start_is_saved() {
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let (host, client) = EngineHost::start_with_evidence(ready(journal)).unwrap();
    let mut checkout = Checkout::new();

    db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let (operation, started) = checkout.start(&client, &["output-marker"]);
    let (ticket, output) = started.unwrap();
    let id = ticket.id();
    let outcome = within(ticket.wait()).await.unwrap();
    assert!(
        refused(&outcome).contains("database is locked"),
        "{outcome:?}"
    );
    assert!(within(output.streams()).await.is_none());
    assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::NotRecorded));
    assert!(!checkout.marker().exists());
    db.execute_batch("ROLLBACK;").unwrap();
    assert_eq!(rows(&db), 0);

    // Nothing was written, so the same operation can be tried again.
    let launch = checkout.launch(&["output-marker"]);
    let revision = launch.manifest().revision().to_owned();
    let (ticket, output) = start(&client, operation, launch).unwrap();
    let id = ticket.id();
    let _streams = within(output.streams()).await.expect("launched");
    let name = operation.to_string();
    let (status, kind, payload) = stored(&db, &name, 1);
    assert_eq!(
        (status.as_str(), kind.as_str()),
        ("RUNNING", "action.started")
    );
    let action = &payload["action"];
    assert_eq!(action["arguments"], json!(["--plan-json", "output-marker"]));
    assert_eq!(action["authorization"]["trust_revision"], revision);
    assert!(is_success(&within(ticket.wait()).await.unwrap()));
    assert!(checkout.marker().is_file());
    until(&client, |state| *state == EvidenceState::Ready).await;
    assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Durable));
    let (status, _, end) = stored(&db, &name, 2);
    assert_eq!(status, "SUCCEEDED");
    assert_eq!(end["action"], *action);
    assert_eq!(end["process"]["exit_code"], 0);
    std::fs::remove_file(checkout.marker()).unwrap();

    // A failed commit: nobody knows what it wrote, so nothing starts any more.
    deferred_failure(&db);
    let (_, started) = checkout.start(&client, &["output-marker"]);
    let (ticket, _output) = started.unwrap();
    let id = ticket.id();
    let outcome = within(ticket.wait()).await.unwrap();
    let reason = refused(&outcome).to_owned();
    assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Failed));
    assert_eq!(
        client.evidence(),
        Some(EvidenceState::Blocked {
            reason: Some(reason.clone())
        })
    );
    db.execute_batch("DROP TRIGGER fail_commit;").unwrap();
    assert!(!client.retry_evidence(), "it has to be reopened");
    let (_, started) = checkout.start(&client, &["output-marker"]);
    assert!(
        matches!(&started, Err(EngineError::StartNotRecorded(text)) if text.contains(&reason)),
        "{:?}",
        started.err()
    );
    host.join().unwrap();
    assert!(!checkout.marker().exists());
    assert_eq!(rows(&db), 2);
}

// Check 12.
#[tokio::test]
async fn an_engine_starts_nothing_that_it_cannot_record() {
    let mut checkout = Checkout::new();
    let (host, client) = EngineHost::start().unwrap();
    assert_eq!(client.evidence(), None);
    assert_eq!(within(client.evidence_changes().next()).await, None);
    assert!(!client.retry_evidence());
    let (_, started) = checkout.start(&client, &["output-marker"]);
    assert!(matches!(started, Err(EngineError::StartNotRecorded(_))));
    host.join().unwrap();

    let (_temp, _paths, journal) = fixture();
    let (host, client) = EngineHost::start_with_evidence(ready(journal)).unwrap();
    let spec = checkout.launch(&["output-marker"]).into_spec();
    let started = client.start_process(spec, Duration::from_secs(60), OutputProtocol::Text);
    assert!(matches!(started, Err(EngineError::StartNotRecorded(_))));
    host.join().unwrap();
    assert!(!checkout.marker().exists());
}

// Check 12: neither before the records of earlier sessions are checked. The host
// can finish that itself.
#[tokio::test]
async fn an_engine_starts_nothing_before_the_recovery_is_complete() {
    let mut checkout = Checkout::new();
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    journal.append(event(OP, OperationStatus::Running)).unwrap();
    let controller = EvidenceController::new(journal, SESSION).unwrap();
    let (host, client) = EngineHost::start_with_evidence(controller).unwrap();
    assert_eq!(
        client.evidence(),
        Some(EvidenceState::Unrecovered { reason: None })
    );
    let (_, started) = checkout.start(&client, &["output-marker"]);
    assert!(matches!(started, Err(EngineError::StartNotRecorded(_))));
    assert!(!checkout.marker().exists());

    db.execute_batch("BEGIN IMMEDIATE;").unwrap();
    assert!(client.retry_evidence());
    until(&client, |state| {
        matches!(state, EvidenceState::Unsaved { operation_id, status: OperationStatus::Interrupted, .. }
            if operation_id == OP)
    })
    .await;
    db.execute_batch("ROLLBACK;").unwrap();
    assert!(client.retry_evidence());
    until(&client, |state| *state == EvidenceState::Ready).await;
    assert_eq!(stored(&db, OP, 2).0, "INTERRUPTED");
    let (_, started) = checkout.start(&client, &["output-marker"]);
    assert!(is_success(
        &within(started.unwrap().0.wait()).await.unwrap()
    ));
    host.join().unwrap();
}

// Check 14.
#[tokio::test]
async fn a_shutdown_tries_to_save_an_end_once_more_and_names_what_is_lost() {
    for recovers in [true, false] {
        let (_temp, paths, journal) = fixture();
        let db = Connection::open(paths.journal()).unwrap();
        let (host, client) = EngineHost::start_with_evidence(ready(journal)).unwrap();
        let mut checkout = Checkout::new();
        let (operation, started) = checkout.start(&client, &["output-release", "30000"]);
        let name = operation.to_string();
        let (ticket, output) = started.unwrap();
        let id = ticket.id();
        let _streams = within(output.streams()).await.expect("launched");
        db.execute_batch("BEGIN IMMEDIATE;").unwrap();
        std::fs::write(checkout.root.join("release"), "").unwrap();
        assert!(is_success(&within(ticket.wait()).await.unwrap()));
        until(&client, |state| {
            matches!(state, EvidenceState::Unsaved { .. })
        })
        .await;
        if recovers {
            db.execute_batch("ROLLBACK;").unwrap();
        }
        let stopped = within(client.request_shutdown(ShutdownChoice::Wait).wait()).await;
        assert_eq!(host.join(), stopped);
        assert_eq!(client.evidence(), None);
        let runs = std::fs::read_to_string(checkout.root.join("runs")).unwrap();
        assert_eq!(runs, "run\n", "the last attempt never runs the program");
        if recovers {
            assert_eq!(stopped, Ok(()));
            assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Durable));
            assert_eq!(stored(&db, &name, 2).0, "SUCCEEDED");
            continue;
        }
        let Err(EngineError::EvidenceClose(text)) = stopped else {
            panic!("a lost end was reported as {stopped:?}");
        };
        for part in [&name, "SUCCEEDED", "database is locked"] {
            assert!(text.contains(part), "{part} in {text}");
        }
        assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Failed));
        db.execute_batch("ROLLBACK;").unwrap();
        assert_eq!(rows(&db), 1);
        // The profile is free, and the next session knows only the start.
        let owner = Arc::new(ProfileOwner::acquire(paths).unwrap());
        let controller = ready(OperationJournal::open(owner).unwrap());
        let (status, kind, payload) = stored(&db, &name, 2);
        assert_eq!(
            (status.as_str(), kind.as_str()),
            ("INTERRUPTED", "restart.interrupted")
        );
        assert_eq!(payload["action"], stored(&db, &name, 1).2["action"]);
        controller.close().unwrap();
    }
}

// Check 15.
#[tokio::test]
async fn the_real_exporter_runs_a_preview_under_a_record() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut checkout = Checkout::new();
    for file in [
        EXPORTER,
        "scripts/lib/harness-profiles.mjs",
        "catalog/harness-profiles.json",
    ] {
        let text = std::fs::read_to_string(repository.join(file)).unwrap();
        write(&checkout.root.join(file), &text);
    }
    write(
        &checkout.root.join("agents/aws/alpha/metadata.json"),
        r#"{"id":"alpha-agent","name":"Alpha","provider":"aws","summary":"x","companion_skills":[],
            "harness_variants":{"codex":"agents/aws/alpha/codex.toml"}}"#,
    );
    write(
        &checkout.root.join("agents/aws/alpha/codex.toml"),
        "name = \"alpha\"\n",
    );
    let target = checkout.temp.path().join("target");
    let options = [
        "--platform",
        "codex",
        "--agents",
        "alpha-agent",
        "--repo",
        target.to_str().unwrap(),
    ];
    let (_temp, paths, journal) = fixture();
    let db = Connection::open(paths.journal()).unwrap();
    let (host, client) = EngineHost::start_with_evidence(ready(journal)).unwrap();
    let operation = checkout.session.register_operation().unwrap();
    let launch = checkout.authorize(
        &HelperOperation::ExportPreview,
        &options,
        &HelperSearch::from_process_path(),
        &HelperSettings::default(),
    );
    let (ticket, output) = start(&client, operation, launch).unwrap();
    let id = ticket.id();
    let (mut out, _err) = within(output.streams()).await.expect("launched");
    let plan = within(out.recv()).await.expect("a plan");
    let outcome = within(ticket.wait()).await.unwrap();
    assert!(is_success(&outcome), "{outcome:?}");
    // This is the display text, which can be shortened and redacted further on.
    let start = r#"{"canonicalization":"sorted-keys-json/v1","confirmable":true,"#;
    assert!(plan.text().starts_with(start), "{}", plan.text());
    host.join().unwrap();
    assert_eq!(client.audit(id), Ok(AuditPersistenceStatus::Durable));
    assert_eq!(stored(&db, &operation.to_string(), 2).0, "SUCCEEDED");
    assert!(!target.exists(), "a preview must not write its target");
}
