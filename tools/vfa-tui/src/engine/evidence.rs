//! Serial, evidence-only admission for **inert caller probes**, not helpers.
//!
//! Owns the real journal and its retained profile lock. Complete bounded startup
//! recovery before admission. Never use this preparation API to launch a real
//! helper: authorization, cancellation and process-tree cleanup are not integrated.
//! A callback panic unwinds normally; its pre-retained unknown-effects evidence
//! blocks admission. No catch_unwind or fabricated successful receipt is used.
//! A transient journal error (queue full, SQLite busy/locked) on a recovery read
//! or a probe start commits nothing and leaves admission as it was; any other
//! error there, or an exhausted recovery sequence, blocks the controller until it
//! is closed and reopened. A failure to persist terminal or recovery evidence
//! keeps that event pending instead, which holds admission closed; `retry_pending`
//! resolves it once persistence recovers (disk-full and I/O errors included), or
//! stops for operator correction on a permanent error such as a conflict.

use rusqlite::ErrorCode;
use serde_json::json;
use uuid::Uuid;

use crate::persistence::operations::{
    CommitReceipt, JournalError, OperationEvent, OperationJournal, OperationStatus,
};

pub const MAX_PENDING_EVENTS: usize = 1;
const BLOCKED: &str = "evidence controller blocked by a journal failure; close and reopen required";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryClass {
    Transient,
    Permanent,
}

pub fn retry_class(error: &JournalError) -> RetryClass {
    match error {
        JournalError::QueueFull => RetryClass::Transient,
        JournalError::Sqlite {
            source: rusqlite::Error::SqliteFailure(error, _),
            ..
        } if matches!(
            error.code,
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked
        ) =>
        {
            RetryClass::Transient
        }
        _ => RetryClass::Permanent,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditStatus {
    Committed(CommitReceipt),
    Failed(RetryClass),
}

/// What an inert probe reports when it returns: its known outcome and the RFC 3339
/// time at which it observed that outcome. The engine never reads the clock, so
/// the caller supplies both the admission time and this observation time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeOutcome {
    pub succeeded: bool,
    pub observed_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeObservation {
    pub start: CommitReceipt,
    /// Only the retained callback return value determines this known outcome.
    pub succeeded: bool,
    pub audit: AuditStatus,
}

#[derive(Debug)]
pub struct PendingEvidence {
    pub event: OperationEvent,
    pub retry_class: RetryClass,
    pub retries: usize,
}

/// One admitted probe at a time, one pending terminal slot, no action retry API.
/// All blocking methods belong on an engine worker, never a UI callback.
pub struct EvidenceController {
    journal: OperationJournal,
    session: String,
    recovered: bool,
    cursor: Option<String>,
    blocked: bool,
    pending: Option<PendingEvidence>,
}

impl EvidenceController {
    pub fn new(mut journal: OperationJournal, session: &str) -> Result<Self, JournalError> {
        let session = identity(session)?;
        journal.claim_evidence_authority()?;
        Ok(Self {
            journal,
            session,
            recovered: false,
            cursor: None,
            blocked: false,
            pending: None,
        })
    }

    pub fn pending(&self) -> Option<&PendingEvidence> {
        self.pending.as_ref()
    }

    pub fn admission_ready(&self) -> bool {
        self.recovered && !self.blocked && self.pending.is_none()
    }

    /// Scan at most one fixed-size page. Returns true only after an empty page
    /// proves completion. Keyset paging includes terminals and does not skip
    /// rows as recovery changes their status. Existing evidence is never edited.
    pub fn recover_step(&mut self, at: &str) -> Result<bool, JournalError> {
        if self.blocked {
            return Err(rejected(BLOCKED));
        }
        if self.pending.is_some() {
            return Err(rejected("unresolved evidence blocks recovery"));
        }
        if self.recovered {
            return Ok(true);
        }
        let at = timestamp(at)?;
        // A transient read failure leaves the cursor in place: retrying resumes.
        let page = match self.journal.recovery_page(self.cursor.as_deref()) {
            Ok(page) => page,
            Err(error) => return Err(self.block_unless_transient(error)),
        };
        if page.is_empty() {
            self.recovered = true;
            return Ok(true);
        }
        for previous in page {
            if matches!(
                previous.status,
                OperationStatus::Queued | OperationStatus::Running | OperationStatus::Cancelling
            ) {
                let Some(sequence) = previous
                    .sequence
                    .checked_add(1)
                    .filter(|sequence| *sequence <= i64::MAX as u64)
                else {
                    // Corrupt or hand-edited evidence: a retry can never succeed.
                    self.blocked = true;
                    return Err(rejected("recovery sequence exhausted"));
                };
                let event = OperationEvent {
                    operation_id: previous.operation_id.clone(),
                    session_id: self.session.clone(),
                    operation_kind: previous.operation_kind,
                    event_kind: "restart.interrupted".into(),
                    status: OperationStatus::Interrupted,
                    sequence,
                    observed_at: at.clone(),
                    payload: json!({"effects":"unknown", "previous_session":previous.session_id,
                        "previous_event_id":previous.last_event_id}),
                };
                self.pending = Some(PendingEvidence {
                    event,
                    retry_class: RetryClass::Transient,
                    retries: 0,
                });
                self.persist_pending()?;
            }
            self.cursor = Some(previous.operation_id);
        }
        Ok(false)
    }

    /// Consumes FnOnce only after a real committed start. Reusing any persisted
    /// operation identity is rejected, even when an identical start would dedup.
    /// Fixed bounded payloads avoid caller-produced terminal builders or errors.
    /// `at` is the admission time on the start event. The terminal event carries
    /// the probe's own `observed_at`; the unwind fallback keeps the admission time
    /// because no outcome was observed.
    pub fn run_probe<F: FnOnce() -> ProbeOutcome>(
        &mut self,
        id: &str,
        at: &str,
        probe: F,
    ) -> Result<ProbeObservation, JournalError> {
        if self.blocked {
            return Err(rejected(BLOCKED));
        }
        if !self.admission_ready() {
            return Err(rejected(
                "admission blocked by recovery or unresolved evidence",
            ));
        }
        let id = identity(id)?;
        let at = timestamp(at)?;
        match self.journal.operation(&id) {
            Ok(None) => {}
            Ok(Some(_)) => return Err(rejected("operation identity already used; never replay")),
            Err(error) => return Err(self.block_unless_transient(error)),
        }
        let start = OperationEvent {
            operation_id: id,
            session_id: self.session.clone(),
            operation_kind: "inert_probe".into(),
            event_kind: "probe.started".into(),
            status: OperationStatus::Running,
            sequence: 1,
            observed_at: at,
            payload: json!({"effects":"none_verified"}),
        };
        let mut terminal = start.clone();
        terminal.sequence = 2;
        terminal.event_kind = "probe.observed".into();
        terminal.status = OperationStatus::Interrupted;
        terminal.payload = json!({"effects":"unknown", "observation":"callback_did_not_return"});
        // Allocate the fallback before the callback and before the start commit.
        // No user-provided builder runs between observing a result and retaining it.
        let pending = PendingEvidence {
            event: terminal,
            retry_class: RetryClass::Transient,
            retries: 0,
        };
        // A transient start failure was rolled back or never sent: no record
        // exists, so admission stays open. Any other failure may have committed a
        // RUNNING start without in-memory terminal evidence, so it blocks.
        let receipt = match self.journal.append(start) {
            Ok(receipt) => receipt,
            Err(error) => return Err(self.block_unless_transient(error)),
        };
        self.pending = Some(pending);
        let outcome = probe();
        let succeeded = outcome.succeeded;
        if let Some(pending) = self.pending.as_mut() {
            pending.event.status = if succeeded {
                OperationStatus::Succeeded
            } else {
                OperationStatus::Failed
            };
            // The known outcome is retained whatever the reported time: an
            // invalid or pre-admission time keeps the admission time, flagged.
            pending.event.payload =
                match observation_time(&pending.event.observed_at, &outcome.observed_at) {
                    Some(observed) => {
                        pending.event.observed_at = observed;
                        json!({"effects":"inert_probe_only", "succeeded":succeeded})
                    }
                    None => json!({"effects":"inert_probe_only", "succeeded":succeeded,
                        "observation_time":"rejected_admission_time_kept"}),
                };
        }
        let audit = match self.persist_pending() {
            Ok(receipt) => AuditStatus::Committed(receipt),
            // Same class as the pending event, so the report and retry agree.
            Err(error) => AuditStatus::Failed(pending_retry_class(&error)),
        };
        Ok(ProbeObservation {
            start: receipt,
            succeeded,
            audit,
        })
    }

    /// Exactly one evidence append, never a callback or action. Transient errors
    /// (including disk-full and I/O) may be retried until the store recovers;
    /// `retries` only counts attempts. Permanent errors retain the original
    /// event and stop here.
    pub fn retry_pending(&mut self) -> Result<CommitReceipt, JournalError> {
        if self.blocked && self.pending.is_none() {
            return Err(rejected(BLOCKED));
        }
        let pending = self
            .pending
            .as_mut()
            .ok_or_else(|| rejected("no pending evidence"))?;
        if pending.retry_class == RetryClass::Permanent {
            return Err(rejected(
                "evidence retry stopped; operator correction required",
            ));
        }
        pending.retries += 1;
        self.persist_pending()
    }

    /// Transient errors (queue full, SQLite busy/locked) commit nothing; every
    /// other journal error blocks admission until the controller is reopened.
    fn block_unless_transient(&mut self, error: JournalError) -> JournalError {
        if retry_class(&error) == RetryClass::Permanent {
            self.blocked = true;
        }
        error
    }

    fn persist_pending(&mut self) -> Result<CommitReceipt, JournalError> {
        let pending = self
            .pending
            .as_ref()
            .ok_or_else(|| rejected("no pending evidence"))?;
        match self.journal.append(pending.event.clone()) {
            Ok(receipt) => {
                self.pending = None;
                Ok(receipt)
            }
            Err(error) => {
                if let Some(pending) = self.pending.as_mut() {
                    pending.retry_class = pending_retry_class(&error);
                }
                Err(error)
            }
        }
    }

    /// Close/join the journal worker, NOT an evidence flush or full shutdown.
    /// Pending events are never silently retried. Choosing to close with pending
    /// evidence discards its in-memory observation; restart can only classify
    /// persisted nonterminal records interrupted with unknown effects. Inspect
    /// `pending()` before making that operator decision. Ok proves worker closure
    /// only, not audit completion or preservation of an uncommitted outcome.
    pub fn close(self) -> Result<(), JournalError> {
        self.journal.close()
    }
}

/// Pending evidence also retries disk-full and I/O errors once the store
/// recovers. Safe even if the failed append in fact committed: the retry is the
/// identical (operation_id, sequence) event, which the journal returns as the
/// existing receipt. The start path keeps `retry_class`, which blocks on these.
fn pending_retry_class(error: &JournalError) -> RetryClass {
    match error {
        JournalError::Sqlite {
            source: rusqlite::Error::SqliteFailure(error, _),
            ..
        } if matches!(
            error.code,
            ErrorCode::DiskFull
                | ErrorCode::SystemIoFailure
                | ErrorCode::CannotOpen
                | ErrorCode::ReadOnly
        ) =>
        {
            RetryClass::Transient
        }
        _ => retry_class(error),
    }
}

fn rejected(message: &str) -> JournalError {
    JournalError::InvalidData(message.into())
}

fn identity(value: &str) -> Result<String, JournalError> {
    let id = Uuid::parse_str(value).map_err(|_| rejected("invalid evidence identity"))?;
    if id.is_nil() {
        return Err(rejected("nil evidence identity"));
    }
    Ok(id.to_string())
}

/// The canonical observation time, only when it is valid and not before admission.
fn observation_time(admitted: &str, observed: &str) -> Option<String> {
    let observed = crate::clock::canonical_rfc3339(observed)?;
    let instant = |value: &str| {
        time::OffsetDateTime::parse(value, &time::format_description::well_known::Rfc3339).ok()
    };
    (instant(&observed)? >= instant(admitted)?).then_some(observed)
}

fn timestamp(value: &str) -> Result<String, JournalError> {
    crate::clock::canonical_rfc3339(value).ok_or_else(|| rejected("invalid evidence timestamp"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sqlite(code: std::ffi::c_int) -> JournalError {
        JournalError::sqlite(
            "fixture",
            rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None),
        )
    }

    #[test]
    fn pending_evidence_retries_io_errors_but_start_path_still_blocks() {
        for code in [
            rusqlite::ffi::SQLITE_FULL,
            rusqlite::ffi::SQLITE_IOERR,
            rusqlite::ffi::SQLITE_CANTOPEN,
            rusqlite::ffi::SQLITE_READONLY,
        ] {
            assert_eq!(pending_retry_class(&sqlite(code)), RetryClass::Transient);
        }
        assert_eq!(
            pending_retry_class(&sqlite(rusqlite::ffi::SQLITE_CONSTRAINT)),
            RetryClass::Permanent
        );
        assert_eq!(
            retry_class(&sqlite(rusqlite::ffi::SQLITE_FULL)),
            RetryClass::Permanent
        );
    }
}
