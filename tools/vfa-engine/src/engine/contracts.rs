//! Minimal owned contracts for the installation-free engine host, which serves
//! read-only reports and bounded process operations.
//!
//! Request IDs are local to one host. A process operation's 2.6 identity is its
//! `RequestId` (D-5). An authorized launch is also recorded under the operation
//! ID that its caller registered in the source session (4.3); showing that
//! operation's state is Desktop work (5.x). The host also owns at most one
//! latest-wins source watch, outside the request queue; it publishes change
//! signals only and never reloads a catalog itself. Native foreground
//! delivery and full Desktop lifecycle remain adapter work.

use std::fmt;

use crate::headless::ReportResult;

use super::operations::{ProcessFacts, ProcessTerminal};
use super::session::ContextTag;

/// Pending, active and unacknowledged terminal requests share this same budget.
pub const MAX_RETAINED_REQUESTS: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RequestId(pub(crate) u64);

impl RequestId {
    pub fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for RequestId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EngineError {
    #[error("engine admission/retention budget is busy")]
    Busy,
    #[error("engine shutdown has been requested")]
    ShuttingDown,
    #[error("engine is stopped or unavailable")]
    Stopped,
    #[error("unknown or explicitly released request {0}")]
    UnknownRequest(RequestId),
    #[error("request {0} has no terminal outcome to release")]
    NotTerminal(RequestId),
    #[error("request ID space exhausted")]
    IdExhausted,
    #[error("engine shared state is poisoned; refusing reuse")]
    StatePoisoned,
    #[error("engine host startup failed: {0}")]
    Startup(String),
    #[error("engine work failed; host will not be reused: {0}")]
    WorkFailed(String),
    #[error("engine host thread panicked")]
    HostPanicked,
    /// A host with a journal starts nothing before its start is saved, and this
    /// one was not. Carries the reason.
    #[error("nothing was started, because its start could not be recorded: {0}")]
    StartNotRecorded(String),
    /// At shutdown, the end of an operation could still not be saved, or the
    /// host's evidence controller failed its explicit close (record D-5).
    /// Carries that text and any earlier host failure; never reported as a
    /// clean stop.
    #[error("evidence controller close failed; shutdown is not clean: {0}")]
    EvidenceClose(String),
    /// The host's source watch could not be torn down cleanly: a watcher's
    /// observed cleanup failed or its supervisor did not complete. Carries
    /// that text and any earlier host failure; never reported as a clean stop,
    /// in the same spirit as `EvidenceClose`.
    #[error("source watch cleanup failed; shutdown is not clean: {0}")]
    WatchCleanup(String),
}

/// The host's single latest-wins source watch. A status describes the watch
/// for `SourceWatchState::context`; it is notification state only, never an
/// execution permit or proof that the catalog was re-read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SourceWatchStatus {
    /// Nothing is requested or the request was cleared.
    Idle,
    /// A watch for the context is being armed.
    Arming,
    /// The context's checkout is watched.
    Armed,
    /// Arming failed or the notification stream stopped; one new
    /// `watch_source` request makes exactly one new attempt.
    Failed(String),
}

/// One observation of the host's source watch. `sequence` is monotonic for
/// the host's lifetime and never reset: it rises once when a watch is armed
/// (closing the load-to-arm gap) and once per drained burst of changes, so a
/// consumer re-observes its source whenever it sees a larger value for the
/// context it loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceWatchState {
    pub context: Option<ContextTag>,
    pub sequence: u64,
    pub status: SourceWatchStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShutdownChoice {
    Wait,
    Cancel,
}

/// Observable request phase (R9.1). `Terminal` is reported only once the
/// outcome is readable, so it agrees with `outcome()` and `release()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestPhase {
    Queued,
    Running,
    /// Cancellation was requested and no outcome is published yet, whether
    /// the request had started or not.
    Cancelling,
    Terminal,
}

/// How far the record of one request got in the operation journal. This and the
/// request's outcome are separate facts, and neither changes the other (R9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditPersistenceStatus {
    /// Nothing is recorded: a report, a process on a host without a journal, or
    /// a launch that was cancelled or refused before its start was saved.
    NotRecorded,
    /// The start is saved, and the end not yet.
    Pending,
    /// The start and the end are saved.
    Durable,
    /// The end could not be saved so far, or a refused start may have been.
    Failed,
}

/// Whether the journal holds the start of one request. Set once, when the host
/// tries to save it, and never changed by what happens to the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRecord {
    /// No start is saved: nothing was tried, or the attempt is known to have
    /// saved nothing.
    NotSaved,
    Saved,
    /// The attempt failed in a way that may have saved it all the same.
    Unknown,
}

/// Cancellation is admission/observation control, not evidence of cleanup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cancellation {
    PreventedLaunch,
    RequestedForStartedWork,
    AlreadyTerminal,
}

#[derive(Debug)]
pub struct ReportOutcome {
    pub request_id: RequestId,
    pub completion: ReportCompletion,
}

#[derive(Debug)]
pub enum ReportCompletion {
    /// A report scan's actual result. Started report work stops only at its
    /// next cooperative cancellation check; a scan that finished before it
    /// saw a cancel keeps its result, with the cancel in
    /// `cancellation_requested`.
    Report {
        report: Box<ReportResult>,
        cancellation_requested: bool,
    },
    /// A process operation's single terminal. `facts` is `None` only for
    /// `LaunchFailed`. As for reports, an observed result wins and a cancel
    /// that arrived while running is recorded in `cancellation_requested`.
    Process {
        terminal: ProcessTerminal,
        facts: Option<ProcessFacts>,
        cancellation_requested: bool,
    },
    CancelledBeforeStart,
    /// A started report scan saw the cancel at a cancellation check and
    /// stopped without a report. Published only after its blocking worker's
    /// JoinHandle completed: the worker's exit is observed, never assumed.
    CancelledWhileRunning,
    Failed(EngineError),
    #[cfg(test)]
    Probe {
        kind: &'static str,
        cancellation_requested: bool,
    },
}
