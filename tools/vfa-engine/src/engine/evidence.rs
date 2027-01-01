//! Serial evidence for authorized launches: a durable start gates the action, and
//! its end is recorded once.
//!
//! Owns the real journal and its retained profile lock. Complete bounded startup
//! recovery before admission. [`EvidenceController::admit`] commits the start of
//! one [`ActionRecord`] and returns its [`Admission`]; start nothing without one.
//! [`EvidenceController::finish`] takes that admission and the observed end. An
//! admission that is dropped instead, for example by a panic, leaves its record
//! INTERRUPTED with unknown effects. Nothing here starts or replays an action, and
//! nothing reads the clock: callers supply every time.
//!
//! A transient journal error (queue full, SQLite busy/locked) on a recovery read
//! or a start commits nothing and leaves admission as it was; any other
//! error there, or an exhausted recovery sequence, blocks the controller until it
//! is closed and reopened. A failure to persist terminal or recovery evidence
//! keeps that event pending instead, which holds admission closed; `retry_pending`
//! resolves it once persistence recovers (disk-full and I/O errors included), or
//! stops for operator correction on a permanent error such as a conflict.
//!
//! [`EvidenceController::run_probe`] admits **inert caller probes** only. It knows
//! no authorization, cancellation or process cleanup: never launch a helper in it.

use std::ffi::OsString;
use std::fmt;
use std::path::{is_separator, Path};
use std::sync::{Arc, Weak};

use rusqlite::ErrorCode;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::persistence::operations::{
    CommitReceipt, JournalError, OperationEvent, OperationJournal, OperationStatus,
    MAX_PAYLOAD_BYTES,
};
use crate::security::redact::redact_recorded;
use crate::security::sanitize::sanitize_line;
use crate::subprocess::bounded::{IoOperation, StopReason, StreamStats};

#[cfg(any(unix, windows))]
use super::execution_manifest::HelperOperation;
use super::operations::{ProcessFacts, ProcessTerminal};
use super::session::NativeFileId;
#[cfg(any(unix, windows))]
use super::trust::AuthorizedLaunch;

pub const MAX_PENDING_EVENTS: usize = 1;
const BLOCKED: &str = "evidence controller blocked by a journal failure; close and reopen required";
/// The most JSON that an action's description may take. The rest of a payload is
/// for what a later event adds to that same description.
const MAX_ACTION_BYTES: usize = MAX_PAYLOAD_BYTES - 4096;
/// Part of it, kept for the count of the options that did not fit.
const OMITTED_BYTES: usize = 64;
/// How much is kept of a longer option when the options do not all fit. Beside
/// ordinary paths, one of each that the exporter has does then.
const CUT_OPTION_BYTES: usize = 1000;
/// The exporter's options that take a path.
const PATH_OPTIONS: [&str; 2] = ["--apply-plan", "--repo"];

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

/// What one authorized launch is, as its journal record says it (R10.1): the
/// operation, the checkout, the program and script, the options and the trust
/// that allowed it.
///
/// Built only from an [`AuthorizedLaunch`], so nothing else can be recorded as
/// authorized. Known credential patterns are redacted, and line breaks and
/// invisible characters replaced.
#[derive(Debug, Clone)]
pub struct ActionRecord {
    kind: &'static str,
    action: Value,
}

impl ActionRecord {
    /// Refuses a launch whose paths alone are too long to record.
    #[cfg(any(unix, windows))]
    pub fn launch(launch: &AuthorizedLaunch) -> Result<Self, JournalError> {
        let (manifest, spec) = (launch.manifest(), launch.spec());
        let source = manifest.context().source();
        // Node's first argument is always the script that the engine resolved.
        let Some((script, options)) = spec.arguments().split_first() else {
            return Err(rejected("an authorized launch names its script"));
        };
        let kind = match manifest.operation() {
            HelperOperation::PackageScript(_) => "package_script",
            HelperOperation::ExportPreview => "export_preview",
            HelperOperation::ExportApply => "export_apply",
        };
        let scope = if manifest.is_complete() {
            "revision"
        } else {
            "one_launch"
        };
        let described = json!({
            "operation": plain_text(&manifest.operation().to_string()),
            "program": path_text(spec.executable()),
            "script": path_text(Path::new(script)),
            "source": {
                "root": path_text(source.root()),
                "native_id": native_id_text(source.native_id()),
            },
            "authorization": { "trust_revision": manifest.revision(), "scope": scope },
        });
        Self::bounded(kind, described, options)
    }

    /// `described` with the `options` in order. If they do not fit, the long ones
    /// are cut. If that is not enough, the last ones are only counted. Nothing else
    /// is ever shortened.
    pub(super) fn bounded(
        kind: &'static str,
        described: Value,
        options: &[OsString],
    ) -> Result<Self, JournalError> {
        let mut action = described;
        action["arguments"] = json!([]);
        let room = MAX_ACTION_BYTES
            .checked_sub(action.to_string().len() + OMITTED_BYTES)
            .ok_or_else(|| rejected("the paths of this action are too long to record"))?;
        // The JSON form of an option and the comma that follows it.
        let size = |option: &Value| option.to_string().len() + 1;
        let mut kept = option_texts(options);
        let mut bytes: usize = kept.iter().map(size).sum();
        if bytes > room {
            kept = kept.into_iter().map(cut).collect();
            bytes = kept.iter().map(size).sum();
        }
        while bytes > room {
            let Some(last) = kept.pop() else { break };
            bytes -= size(&last);
        }
        if kept.len() < options.len() {
            action["arguments_omitted"] = (options.len() - kept.len()).into();
        }
        action["arguments"] = kept.into();
        Ok(Self { kind, action })
    }
}

/// The durable start of one action. It is needed to record the end, once: hand it
/// back to [`EvidenceController::finish`]. Dropped instead, it leaves the record
/// INTERRUPTED with unknown effects.
#[derive(Debug)]
#[must_use]
pub struct Admission {
    start: CommitReceipt,
    alive: Arc<()>,
}

impl Admission {
    pub fn start(&self) -> &CommitReceipt {
        &self.start
    }
}

/// How an admitted action ended, as far as anyone observed it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum ActionEnd {
    /// The one terminal of the process that was started, with its facts.
    Process {
        terminal: ProcessTerminal,
        facts: Option<ProcessFacts>,
        cancellation_requested: bool,
    },
    /// A cancel came after the start was saved and before anything was started.
    CancelledBeforeLaunch,
    /// Nobody saw how it ended.
    NotObserved,
}

impl ActionEnd {
    /// The operation's terminal status. A stop counts as a cancel or a timeout
    /// only with a verified cleanup (design D7 and D10); without one it failed.
    pub fn status(&self) -> OperationStatus {
        let (terminal, facts) = match self {
            Self::Process {
                terminal, facts, ..
            } => (terminal, facts),
            Self::CancelledBeforeLaunch => return OperationStatus::Cancelled,
            Self::NotObserved => return OperationStatus::Interrupted,
        };
        match terminal {
            ProcessTerminal::Exited { code: Some(0) }
                if facts.as_ref().is_some_and(|facts| {
                    facts.io_error.is_none() && facts.protocol_error.is_none()
                }) =>
            {
                OperationStatus::Succeeded
            }
            ProcessTerminal::Stopped {
                reason: StopReason::Requested,
            } => OperationStatus::Cancelled,
            ProcessTerminal::Stopped {
                reason: StopReason::Timeout,
            } => OperationStatus::TimedOut,
            ProcessTerminal::Stopped {
                reason: StopReason::Protocol | StopReason::Io,
            }
            | ProcessTerminal::Exited { .. }
            | ProcessTerminal::CleanupUnverified { .. }
            | ProcessTerminal::LaunchFailed => OperationStatus::Failed,
        }
    }

    fn label(&self) -> &'static str {
        match self {
            Self::Process { terminal, .. } => match terminal {
                ProcessTerminal::Exited { .. } => "exited",
                ProcessTerminal::Stopped { .. } => "stopped",
                ProcessTerminal::CleanupUnverified { .. } => "cleanup_unverified",
                ProcessTerminal::LaunchFailed => "launch_failed",
            },
            Self::CancelledBeforeLaunch => "cancelled_before_launch",
            Self::NotObserved => "not_observed",
        }
    }

    /// What is known about the action's writes: none without an attempt to start
    /// it, and otherwise nothing. A launch can fail after the program was started,
    /// so a failed one does not say that nothing ran.
    fn effects(&self) -> &'static str {
        match self {
            Self::CancelledBeforeLaunch => "none_verified",
            Self::Process { .. } | Self::NotObserved => "unknown",
        }
    }

    fn payload(&self, action: Value) -> Value {
        let mut payload = json!({"action": action, "effects": self.effects(), "end": self.label()});
        if let Self::Process {
            facts,
            cancellation_requested,
            ..
        } = self
        {
            payload["cancellation_requested"] = (*cancellation_requested).into();
            payload["process"] = facts.as_ref().map(process_payload).into();
        }
        payload
    }
}

/// What [`EvidenceController::finish`] recorded. A failed save changes only
/// `audit`, never the status (R10.9).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionObservation {
    pub start: CommitReceipt,
    pub status: OperationStatus,
    pub audit: AuditStatus,
}

/// What the controller can take next, and what holds it up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceState {
    /// The records of earlier sessions are not all checked yet.
    Unrecovered { reason: Option<String> },
    /// An action can be admitted.
    Ready,
    /// The start of this operation is saved and its end is not known yet.
    Recording { operation_id: String },
    /// The end of this operation is known and not saved.
    Unsaved {
        operation_id: String,
        status: OperationStatus,
        /// `Permanent`: only an operator can correct this, not another attempt.
        retry: RetryClass,
        retries: usize,
        reason: Option<String>,
    },
    /// A journal failure may have saved something. Close and reopen it.
    Blocked { reason: Option<String> },
}

impl fmt::Display for EvidenceState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self {
            Self::Ready => return formatter.write_str("ready"),
            Self::Recording { operation_id } => {
                return write!(formatter, "operation {operation_id} is being recorded");
            }
            Self::Unrecovered { reason } => {
                formatter.write_str("the records of earlier sessions are not checked yet")?;
                reason
            }
            Self::Unsaved {
                operation_id,
                status,
                reason,
                ..
            } => {
                let status = status.as_str();
                write!(
                    formatter,
                    "the end of operation {operation_id} ({status}) is not saved"
                )?;
                reason
            }
            Self::Blocked { reason } => {
                formatter.write_str("the journal failed and must be reopened")?;
                reason
            }
        };
        match reason {
            Some(reason) => write!(formatter, ": {reason}"),
            None => Ok(()),
        }
    }
}

#[derive(Debug)]
pub struct PendingEvidence {
    pub event: OperationEvent,
    pub retry_class: RetryClass,
    pub retries: usize,
}

/// One admitted action at a time, one pending terminal slot, no action retry API.
/// All blocking methods belong on an engine worker, never a UI callback.
pub struct EvidenceController {
    journal: OperationJournal,
    session: String,
    recovered: bool,
    cursor: Option<String>,
    blocked: bool,
    /// The last journal failure that nothing has made up for yet.
    failure: Option<String>,
    /// Held from a durable start until the end is committed.
    pending: Option<PendingEvidence>,
    /// Alive as long as the [`Admission`] of the action that `pending` belongs to.
    in_flight: Weak<()>,
}

impl EvidenceController {
    /// As [`Self::new`], for a session that begins now: its identity is made
    /// here, so every start of an application is a session of its own (D8).
    pub fn new_session(journal: OperationJournal) -> Result<Self, JournalError> {
        Self::new(journal, &Uuid::new_v4().to_string())
    }

    pub fn new(mut journal: OperationJournal, session: &str) -> Result<Self, JournalError> {
        let session = identity(session)?;
        journal.claim_evidence_authority()?;
        Ok(Self {
            journal,
            session,
            recovered: false,
            cursor: None,
            blocked: false,
            failure: None,
            pending: None,
            in_flight: Weak::new(),
        })
    }

    /// Evidence that waits to be saved. `None` while an admitted action runs: its
    /// end is not known yet.
    pub fn pending(&self) -> Option<&PendingEvidence> {
        self.pending.as_ref().filter(|_| !self.is_in_flight())
    }

    pub fn admission_ready(&self) -> bool {
        self.recovered && !self.blocked && self.pending.is_none()
    }

    pub fn state(&self) -> EvidenceState {
        let reason = self.failure.clone();
        match &self.pending {
            Some(pending) if self.is_in_flight() => EvidenceState::Recording {
                operation_id: pending.event.operation_id.clone(),
            },
            Some(pending) => EvidenceState::Unsaved {
                operation_id: pending.event.operation_id.clone(),
                status: pending.event.status,
                retry: pending.retry_class,
                retries: pending.retries,
                reason,
            },
            None if self.blocked => EvidenceState::Blocked { reason },
            None if !self.recovered => EvidenceState::Unrecovered { reason },
            None => EvidenceState::Ready,
        }
    }

    fn is_in_flight(&self) -> bool {
        self.in_flight.strong_count() > 0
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
        self.failure = None;
        if page.is_empty() {
            self.recovered = true;
            return Ok(true);
        }
        for previous in page {
            if !previous.status.is_terminal() {
                let Some(sequence) = previous
                    .sequence
                    .checked_add(1)
                    .filter(|sequence| *sequence <= i64::MAX as u64)
                else {
                    // Corrupt or hand-edited evidence: a retry can never succeed.
                    return Err(
                        self.block_unless_transient(rejected("recovery sequence exhausted"))
                    );
                };
                let mut payload = json!({"effects":"unknown",
                    "previous_session":previous.session_id,
                    "previous_event_id":previous.last_event_id});
                // Repeated, so that an operation's last event always says what it
                // was. Another version may have written more than fits here.
                if let Some(action) = previous
                    .payload
                    .get("action")
                    .filter(|action| action.to_string().len() <= MAX_ACTION_BYTES)
                {
                    payload["action"] = action.clone();
                }
                self.pending = Some(PendingEvidence {
                    event: OperationEvent {
                        operation_id: previous.operation_id.clone(),
                        session_id: self.session.clone(),
                        operation_kind: previous.operation_kind,
                        event_kind: "restart.interrupted".into(),
                        status: OperationStatus::Interrupted,
                        sequence,
                        observed_at: at.clone(),
                        payload,
                    },
                    retry_class: RetryClass::Transient,
                    retries: 0,
                });
                self.persist_pending()?;
            }
            self.cursor = Some(previous.operation_id);
        }
        Ok(false)
    }

    /// Commit the start of `action` under a new operation ID. Only the returned
    /// admission permits starting it, and one that is refused has started nothing.
    /// Reusing a persisted ID is refused, so a duplicate request cannot run twice.
    pub fn admit(
        &mut self,
        id: &str,
        at: &str,
        action: &ActionRecord,
    ) -> Result<Admission, JournalError> {
        let started = json!({"action": action.action, "effects": "none_verified"});
        let lost = ActionEnd::NotObserved.payload(action.action.clone());
        self.begin(
            id,
            at,
            action.kind,
            ("action.started", started),
            ("action.finished", lost),
        )
    }

    /// Record how the admitted action ended, once. A save that fails leaves this
    /// same event pending and says so in `audit`; the status stays what it is.
    pub fn finish(
        &mut self,
        admission: Admission,
        end: &ActionEnd,
        observed_at: &str,
    ) -> Result<ActionObservation, JournalError> {
        let start = admission.start.clone();
        self.conclude(admission, end, observed_at)?;
        Ok(ActionObservation {
            start,
            status: end.status(),
            audit: self.save(),
        })
    }

    /// The first half of [`Self::finish`]: retain the end without any I/O.
    pub(crate) fn conclude(
        &mut self,
        admission: Admission,
        end: &ActionEnd,
        observed_at: &str,
    ) -> Result<(), JournalError> {
        let action = match &self.pending {
            Some(pending) => pending.event.payload["action"].clone(),
            None => Value::Null,
        };
        self.settle(admission, end.status(), end.payload(action), observed_at)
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
        let admission = self.begin(
            id,
            at,
            "inert_probe",
            ("probe.started", json!({"effects":"none_verified"})),
            (
                "probe.observed",
                json!({"effects":"unknown", "observation":"callback_did_not_return"}),
            ),
        )?;
        let start = admission.start.clone();
        // A panic here drops the admission and leaves the event above pending.
        let ProbeOutcome {
            succeeded,
            observed_at,
        } = probe();
        let status = if succeeded {
            OperationStatus::Succeeded
        } else {
            OperationStatus::Failed
        };
        let payload = json!({"effects":"inert_probe_only", "succeeded":succeeded});
        self.settle(admission, status, payload, &observed_at)?;
        Ok(ProbeObservation {
            start,
            succeeded,
            audit: self.save(),
        })
    }

    /// Commit a start under an unused identity. The event for an end that nobody
    /// reports is allocated before that, so retaining it cannot fail.
    fn begin(
        &mut self,
        id: &str,
        at: &str,
        operation_kind: &str,
        (started, payload): (&str, Value),
        (ended, lost): (&str, Value),
    ) -> Result<Admission, JournalError> {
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
            operation_kind: operation_kind.into(),
            event_kind: started.into(),
            status: OperationStatus::Running,
            sequence: 1,
            observed_at: at,
            payload,
        };
        let pending = PendingEvidence {
            event: OperationEvent {
                event_kind: ended.into(),
                status: OperationStatus::Interrupted,
                sequence: 2,
                payload: lost,
                ..start.clone()
            },
            retry_class: RetryClass::Transient,
            retries: 0,
        };
        let alive = Arc::new(());
        // A transient start failure was rolled back or never sent: no record
        // exists, so admission stays open. Any other failure may have committed a
        // RUNNING start without in-memory terminal evidence, so it blocks.
        let start = match self.journal.append(start) {
            Ok(receipt) => receipt,
            Err(error) => return Err(self.block_unless_transient(error)),
        };
        self.failure = None;
        self.pending = Some(pending);
        self.in_flight = Arc::downgrade(&alive);
        Ok(Admission { start, alive })
    }

    /// Replace the end that was retained for the action of `admission`, in memory
    /// only: a known outcome is kept whatever a save does.
    fn settle(
        &mut self,
        admission: Admission,
        status: OperationStatus,
        payload: Value,
        observed_at: &str,
    ) -> Result<(), JournalError> {
        let known = Weak::ptr_eq(&self.in_flight, &Arc::downgrade(&admission.alive));
        let Some(pending) = self.pending.as_mut().filter(|_| known) else {
            return Err(rejected("this admission is not for the action in flight"));
        };
        pending.event.status = status;
        pending.event.payload = payload;
        // An invalid time, or one before admission, keeps the admission time and
        // says so. It never costs the known outcome.
        match observation_time(&pending.event.observed_at, observed_at) {
            Some(observed) => pending.event.observed_at = observed,
            None => {
                pending.event.payload["observation_time"] = "rejected_admission_time_kept".into();
            }
        }
        Ok(())
    }

    /// Exactly one evidence append, never a callback or action. Transient errors
    /// (including disk-full and I/O) may be retried until the store recovers;
    /// `retries` only counts attempts. Permanent errors retain the original
    /// event and stop here. Refused while the action still runs.
    pub fn retry_pending(&mut self) -> Result<CommitReceipt, JournalError> {
        if self.blocked && self.pending.is_none() {
            return Err(rejected(BLOCKED));
        }
        if self.is_in_flight() {
            return Err(rejected("the end of the running action is not known yet"));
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
        self.failure = Some(error.to_string());
        error
    }

    /// The first save of a known end.
    pub(crate) fn save(&mut self) -> AuditStatus {
        match self.persist_pending() {
            Ok(receipt) => AuditStatus::Committed(receipt),
            // Same class as the pending event, so the report and retry agree.
            Err(error) => AuditStatus::Failed(pending_retry_class(&error)),
        }
    }

    fn persist_pending(&mut self) -> Result<CommitReceipt, JournalError> {
        let pending = self
            .pending
            .as_ref()
            .ok_or_else(|| rejected("no pending evidence"))?;
        match self.journal.append(pending.event.clone()) {
            Ok(receipt) => {
                self.pending = None;
                self.failure = None;
                Ok(receipt)
            }
            Err(error) => {
                if let Some(pending) = self.pending.as_mut() {
                    pending.retry_class = pending_retry_class(&error);
                }
                self.failure = Some(error.to_string());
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

/// `text` on one line, without known credentials.
fn plain_text(text: &str) -> String {
    sanitize_line(&redact_recorded(text))
}

/// A path. The credential patterns see one name of an absolute path at a time: the
/// whole is long enough to pass for base64. Any other text with slashes is seen
/// whole, because it could be just that.
fn path_text(path: &Path) -> String {
    let text = path.to_string_lossy();
    if !path.is_absolute() {
        return plain_text(&text);
    }
    text.split_inclusive(is_separator)
        .map(|part| {
            let name = part.trim_end_matches(is_separator);
            plain_text(name) + &part[name.len()..]
        })
        .collect()
}

/// The options in order. A path is checked as one only where the exporter takes
/// it.
fn option_texts(options: &[OsString]) -> Vec<Value> {
    let mut takes_path = false;
    let text = |option: &OsString| {
        let whole = option.to_string_lossy();
        let is_path = std::mem::replace(&mut takes_path, PATH_OPTIONS.contains(&&*whole));
        let text = match whole.split_once('=') {
            _ if is_path => path_text(option.as_ref()),
            Some((name, path)) if PATH_OPTIONS.contains(&name) => {
                format!("{name}={}", path_text(path.as_ref()))
            }
            _ => plain_text(&whole),
        };
        text.into()
    };
    options.iter().map(text).collect()
}

/// A long option as its start and its length, which no whole option looks like.
fn cut(option: Value) -> Value {
    match option.as_str() {
        Some(text) if text.len() > CUT_OPTION_BYTES => {
            let start = &text[..text.floor_char_boundary(CUT_OPTION_BYTES)];
            json!({"start": start, "bytes": text.len()})
        }
        _ => option,
    }
}

/// As text: these numbers do not fit every JSON reader.
fn native_id_text(id: NativeFileId) -> String {
    match id {
        NativeFileId::Unix { device, inode } => format!("unix:{device:x}:{inode:x}"),
        NativeFileId::Windows { volume, file } => format!("windows:{volume:x}:{file:x}"),
    }
}

/// Numbers and fixed labels only, nothing that the process itself chose.
fn process_payload(facts: &ProcessFacts) -> Value {
    let stop = |reason| match reason {
        StopReason::Requested => "requested",
        StopReason::Timeout => "timeout",
        StopReason::Protocol => "protocol",
        StopReason::Io => "io",
    };
    let operation = |operation| match operation {
        IoOperation::StdoutRead => "stdout_read",
        IoOperation::StderrRead => "stderr_read",
        IoOperation::RootWait => "root_wait",
        IoOperation::RootStop => "root_stop",
        IoOperation::GroupStop => "group_stop",
        IoOperation::JobStop => "job_stop",
        IoOperation::JobDrain => "job_drain",
    };
    let stream = |stats: &StreamStats| {
        json!({
            "bytes_read": stats.bytes_read,
            "eof": stats.eof,
            "dropped_bytes": stats.dropped_bytes,
            "dropped_records": stats.dropped_records,
            "truncated_bytes": stats.truncated_bytes,
            "truncated_records": stats.truncated_records,
        })
    };
    json!({
        "exit_code": facts.exit_code,
        "stop_reason": facts.stop_reason.map(stop),
        "reaped": facts.root_reaped,
        "cleanup_verified": facts.descendant_cleanup_verified,
        "io_error": facts.io_error.map(|failure| {
            json!({"operation": operation(failure.operation), "kind": failure.kind.to_string()})
        }),
        "protocol_error": facts.protocol_error.map(|error| error.to_string()),
        "stdout": stream(&facts.stdout),
        "stderr": stream(&facts.stderr),
    })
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
    use crate::engine::export_protocol::ProtocolError;
    use crate::subprocess::bounded::IoFailure;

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

    const REASONS: [StopReason; 4] = [
        StopReason::Requested,
        StopReason::Timeout,
        StopReason::Protocol,
        StopReason::Io,
    ];

    fn facts(exit_code: Option<i32>) -> ProcessFacts {
        ProcessFacts {
            exit_code,
            stop_reason: None,
            root_wait_observed: true,
            root_reaped: true,
            descendant_cleanup_verified: false,
            io_error: None,
            protocol_error: None,
            stdout: StreamStats::default(),
            stderr: StreamStats::default(),
        }
    }

    // Check 8 of `.kiro/specs/gpui-desktop/evals/task-4.3.md`, written out.
    #[test]
    fn every_end_has_one_status_and_one_statement_about_effects() {
        use OperationStatus::{Cancelled, Failed, Interrupted, Succeeded, TimedOut};
        let process = |terminal, facts| ActionEnd::Process {
            terminal,
            facts,
            cancellation_requested: true,
        };
        let exited = |code, facts| process(ProcessTerminal::Exited { code }, facts);
        let stopped = |reason| process(ProcessTerminal::Stopped { reason }, Some(facts(None)));
        let unread = ProcessFacts {
            io_error: Some(IoFailure {
                operation: IoOperation::StdoutRead,
                kind: std::io::ErrorKind::BrokenPipe,
            }),
            ..facts(Some(0))
        };
        let misread = ProcessFacts {
            protocol_error: Some(ProtocolError::Incomplete),
            ..facts(Some(0))
        };
        let unknown = "unknown";
        let mut table = vec![
            (
                exited(Some(0), Some(facts(Some(0)))),
                Succeeded,
                "exited",
                unknown,
            ),
            // Exit code 0 beside an unread or refused output is no success.
            (exited(Some(0), Some(unread)), Failed, "exited", unknown),
            (exited(Some(0), Some(misread)), Failed, "exited", unknown),
            (exited(Some(0), None), Failed, "exited", unknown),
            (
                exited(Some(7), Some(facts(Some(7)))),
                Failed,
                "exited",
                unknown,
            ),
            (exited(None, Some(facts(None))), Failed, "exited", unknown),
            (
                stopped(StopReason::Requested),
                Cancelled,
                "stopped",
                unknown,
            ),
            (stopped(StopReason::Timeout), TimedOut, "stopped", unknown),
            (stopped(StopReason::Protocol), Failed, "stopped", unknown),
            (stopped(StopReason::Io), Failed, "stopped", unknown),
            (
                process(ProcessTerminal::LaunchFailed, None),
                Failed,
                "launch_failed",
                unknown,
            ),
            (
                ActionEnd::CancelledBeforeLaunch,
                Cancelled,
                "cancelled_before_launch",
                "none_verified",
            ),
            (ActionEnd::NotObserved, Interrupted, "not_observed", unknown),
        ];
        // Without a verified cleanup, no stop is a cancel or a timeout.
        for reason in REASONS.map(Some).into_iter().chain([None]) {
            let terminal = ProcessTerminal::CleanupUnverified { reason };
            table.push((
                process(terminal, Some(facts(Some(0)))),
                Failed,
                "cleanup_unverified",
                unknown,
            ));
        }
        for (end, status, label, effects) in table {
            assert_eq!(end.status(), status, "{end:?}");
            let payload = end.payload(json!({"operation": "same"}));
            assert_eq!(payload["end"], label, "{end:?}");
            assert_eq!(payload["effects"], effects, "{end:?}");
            assert_eq!(payload["action"], json!({"operation": "same"}));
            let of_a_process = matches!(end, ActionEnd::Process { .. });
            assert_eq!(payload.get("process").is_some(), of_a_process, "{end:?}");
            assert_eq!(
                payload.get("cancellation_requested") == Some(&true.into()),
                of_a_process,
                "{end:?}"
            );
        }
    }

    // Check 4.
    #[test]
    fn an_option_is_checked_as_a_path_only_where_it_is_one() {
        let texts = |options: &[&str]| {
            let options: Vec<_> = options.iter().map(OsString::from).collect();
            Value::from(option_texts(&options))
        };
        let names = "Users/someone/Documents/Projects/Clients/Example";
        let root = if cfg!(windows) { "C:/" } else { "/" };
        let path = format!("{root}{names}");
        let (repo, plan) = (format!("--repo={path}"), format!("--apply-plan={path}"));
        let options = [
            "--repo",
            &path,
            &repo,
            "--all",
            "--apply-plan",
            &path,
            &plan,
        ];
        assert_eq!(texts(&options), json!(options));
        // Anything else could be a key, also where a path is missing or relative.
        assert_eq!(
            texts(&["--repo", &format!("--agents={names}"), "--repo", names]),
            json!(["--repo", "--[REDACTED]", "--repo", "[REDACTED]"])
        );
        let repo = format!("--repo={names}");
        assert_eq!(texts(&[&repo]), json!(["--repo=[REDACTED]"]));
        assert_eq!(texts(&["--repo", "../here"]), json!(["--repo", "../here"]));
        assert_eq!(
            texts(&[
                names,
                "--repo",
                ".",
                names,
                "--repository",
                names,
                "--repo=.",
                names
            ]),
            json!([
                "[REDACTED]",
                "--repo",
                ".",
                "[REDACTED]",
                "--repository",
                "[REDACTED]",
                "--repo=.",
                "[REDACTED]"
            ])
        );
        assert_eq!(
            texts(&[&format!("--key=/{names}")]),
            json!(["--[REDACTED]"])
        );
        let path = format!("{root}ghp_{}/checkout", "a".repeat(36));
        let shown = format!("{root}[REDACTED]/checkout");
        let repo = format!("--repo={path}");
        assert_eq!(
            texts(&["--repo", &path, &repo]),
            json!(["--repo", shown, format!("--repo={shown}")])
        );
    }

    // Check 4.
    #[test]
    fn options_are_whole_if_they_fit_and_else_the_long_ones_are_cut() {
        let described = json!({"operation": "same", "program": "/usr/bin/node"});
        let size = |value: &Value| value.to_string().len();
        for option in [
            String::new(),
            "a".into(),
            "\"".repeat(9000),
            "\\".repeat(500),
            "é".repeat(300),
            "x".to_owned() + &"é".repeat(5000),
        ] {
            for count in [0, 1, 2, 40, 5000 / (option.len() / 100 + 1)] {
                let options = vec![OsString::from(&option); count];
                let ActionRecord { action, .. } =
                    ActionRecord::bounded("same", described.clone(), &options).unwrap();
                assert!(size(&action) <= MAX_ACTION_BYTES, "{count} of {option}");
                let mut whole = described.clone();
                whole["arguments"] = vec![option.as_str(); count].into();
                if size(&whole) + OMITTED_BYTES < MAX_ACTION_BYTES {
                    assert_eq!(action, whole);
                    continue;
                }
                assert_eq!(action["program"], described["program"]);
                let kept = action["arguments"].as_array().unwrap();
                let omitted = action
                    .get("arguments_omitted")
                    .map_or(0, |count| count.as_u64().unwrap() as usize);
                assert_eq!(kept.len() + omitted, count);
                if option.len() <= CUT_OPTION_BYTES {
                    assert!(kept.iter().all(|kept| *kept == option));
                } else {
                    let start = kept[0]["start"].as_str().unwrap();
                    assert!(option.starts_with(start));
                    // A character that does not fit in full is left out.
                    assert!((CUT_OPTION_BYTES - 3..=CUT_OPTION_BYTES).contains(&start.len()));
                    let cut = json!({"start": start, "bytes": option.len()});
                    assert!(kept.iter().all(|kept| *kept == cut));
                }
                let next = size(&kept[0]) + 1;
                assert!(omitted == 0 || size(&action) + next + OMITTED_BYTES > MAX_ACTION_BYTES);
            }
        }
        let path = "a".repeat(MAX_ACTION_BYTES);
        assert!(ActionRecord::bounded("same", json!({"program": path}), &[]).is_err());
    }

    // Check 4: the longest end fits beside the longest description.
    #[test]
    fn the_rest_of_a_payload_fits_beside_the_longest_description() {
        let stream = StreamStats {
            bytes_read: u64::MAX,
            eof: false,
            dropped_bytes: u64::MAX,
            dropped_records: u64::MAX,
            truncated_bytes: u64::MAX,
            truncated_records: u64::MAX,
        };
        let end = ActionEnd::Process {
            terminal: ProcessTerminal::CleanupUnverified {
                reason: Some(StopReason::Requested),
            },
            facts: Some(ProcessFacts {
                stop_reason: Some(StopReason::Requested),
                io_error: Some(IoFailure {
                    operation: IoOperation::StdoutRead,
                    kind: std::io::ErrorKind::StaleNetworkFileHandle,
                }),
                protocol_error: Some(ProtocolError::RecordLimit),
                stdout: stream,
                stderr: stream,
                ..facts(Some(i32::MIN))
            }),
            cancellation_requested: false,
        };
        let rest = end.payload(Value::Null).to_string().len();
        // The remark about a refused time is added to that.
        assert!(
            rest + 100 < MAX_PAYLOAD_BYTES - MAX_ACTION_BYTES,
            "{rest} bytes"
        );
    }

    #[test]
    fn a_native_file_id_is_text_for_both_systems() {
        let unix = NativeFileId::Unix {
            device: 0x801,
            inode: u64::MAX,
        };
        assert_eq!(native_id_text(unix), "unix:801:ffffffffffffffff");
        let windows = NativeFileId::Windows {
            volume: 0x1a2b,
            file: u128::MAX,
        };
        assert_eq!(
            native_id_text(windows),
            "windows:1a2b:ffffffffffffffffffffffffffffffff"
        );
    }
}
