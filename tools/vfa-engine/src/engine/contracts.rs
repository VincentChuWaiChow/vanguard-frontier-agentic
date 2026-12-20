//! Minimal owned contracts for the installation-free engine host, which serves
//! read-only reports and bounded process operations.
//!
//! Request IDs are local to one host. A process operation's 2.6 identity is its
//! `RequestId` (D-5); binding it to journal operation IDs and Desktop session or
//! source contexts is later work (4.3, 5.x). Native foreground delivery and
//! full Desktop lifecycle remain adapter work.

use std::fmt;

use crate::headless::ReportResult;

use super::operations::{ProcessFacts, ProcessTerminal};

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
    /// The host's evidence controller failed its explicit close at shutdown
    /// (record D-5). Carries the journal error text and any earlier host
    /// failure; never reported as a clean stop.
    #[error("evidence controller close failed; shutdown is not clean: {0}")]
    EvidenceClose(String),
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
