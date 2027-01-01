//! Bounded process operations run by the engine host (task 2.6, decisions D-1
//! to D-9 of `.kiro/specs/gpui-desktop/evals/task-2.6-windows.md`).
//!
//! An operation launches through the safe redacted display projection and is
//! supervised by `subprocess::bounded`; its terminal is derived from the
//! supervisor's own facts by the pure [`terminal`] mapping. Cancellation never
//! enters that mapping: an observed natural exit wins over a late cancel, which
//! the host records separately as `cancellation_requested`. No authorization,
//! preview binding or trust check happens here (D-9); callers pass an already
//! validated `ProgramSpec`.

use std::time::Duration;

use tokio::sync::{mpsc, oneshot, Notify};

use crate::engine::export_protocol::ProtocolError;
use crate::subprocess::bounded::{
    IoFailure, IoOperation, OutputCompletion, OutputProtocol, OutputRecord, StopReason, StreamStats,
};
use crate::subprocess::program::ProgramSpec;
use crate::subprocess::SubprocessExecutor;

use super::contracts::EngineError;

/// One output stream of a process: its redacted lines, in order, until it ends.
pub type OutputStream = mpsc::Receiver<OutputRecord>;
/// The two safe display record streams of one launched operation.
pub type ProcessStreams = (OutputStream, OutputStream);

/// Owned copy of the supervisor's terminal facts (`OutputCompletion` without
/// its private export parser and budget reservation).
#[derive(Debug, Clone)]
pub struct ProcessFacts {
    pub exit_code: Option<i32>,
    pub stop_reason: Option<StopReason>,
    pub root_wait_observed: bool,
    pub root_reaped: bool,
    pub descendant_cleanup_verified: bool,
    pub io_error: Option<IoFailure>,
    pub protocol_error: Option<ProtocolError>,
    pub stdout: StreamStats,
    pub stderr: StreamStats,
}

impl From<&OutputCompletion> for ProcessFacts {
    fn from(completion: &OutputCompletion) -> Self {
        Self {
            exit_code: completion.exit_code,
            stop_reason: completion.stop_reason,
            root_wait_observed: completion.root_wait_observed,
            root_reaped: completion.root_reaped,
            descendant_cleanup_verified: completion.descendant_cleanup_verified,
            io_error: completion.io_error,
            protocol_error: completion.protocol_error,
            stdout: completion.stdout,
            stderr: completion.stderr,
        }
    }
}

/// The one terminal of a started operation (D-3). Only `Exited` is a natural
/// end; `CleanupUnverified` is never success and never `Stopped`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessTerminal {
    /// The root exited on its own: no stop reason and no cleanup failure.
    Exited { code: Option<i32> },
    /// The engine stopped the root and the descendant cleanup was verified.
    Stopped { reason: StopReason },
    /// A stop without verified descendant cleanup, or a failed job/group stop
    /// or job drain (also after a natural exit). Always so on Unix before 2.2.
    CleanupUnverified { reason: Option<StopReason> },
    /// The process could not be started; the host keeps running.
    LaunchFailed,
}

/// Pure D-3 mapping from supervisor facts; cancellation is deliberately not an
/// input, so a late cancel can never turn an observed exit into a stop.
pub fn terminal(facts: &ProcessFacts) -> ProcessTerminal {
    let cleanup_failed = facts.io_error.is_some_and(|failure| {
        matches!(
            failure.operation,
            IoOperation::JobStop | IoOperation::JobDrain | IoOperation::GroupStop
        )
    });
    match facts.stop_reason {
        _ if cleanup_failed => ProcessTerminal::CleanupUnverified {
            reason: facts.stop_reason,
        },
        Some(reason) if facts.descendant_cleanup_verified => ProcessTerminal::Stopped { reason },
        Some(reason) => ProcessTerminal::CleanupUnverified {
            reason: Some(reason),
        },
        None => ProcessTerminal::Exited {
            code: facts.exit_code,
        },
    }
}

/// Caller side of the post-launch delivery (D-6).
pub struct ProcessOutput {
    receiver: oneshot::Receiver<ProcessStreams>,
}

impl ProcessOutput {
    /// Resolves once the launch is decided: the streams after a successful
    /// launch, `None` when nothing was launched (cancelled before launch,
    /// a start that could not be recorded, launch failure or a failed host).
    /// Runtime-neutral; no Tokio executor is required to await it.
    pub async fn streams(self) -> Option<ProcessStreams> {
        self.receiver.await.ok()
    }
}

/// Host side of one process operation.
pub(crate) struct ProcessWork {
    spec: ProgramSpec,
    timeout: Duration,
    protocol: OutputProtocol,
    output: oneshot::Sender<ProcessStreams>,
    /// Test-only trigger (decision 2): once notified after launch, the
    /// supervisor task is aborted, as a panic in it would end it.
    #[cfg(test)]
    pub(crate) fail_supervisor: Option<std::sync::Arc<Notify>>,
}

impl ProcessWork {
    pub(crate) fn new(
        spec: ProgramSpec,
        timeout: Duration,
        protocol: OutputProtocol,
    ) -> (Self, ProcessOutput) {
        let (output, receiver) = oneshot::channel();
        (
            Self {
                spec,
                timeout,
                protocol,
                output,
                #[cfg(test)]
                fail_supervisor: None,
            },
            ProcessOutput { receiver },
        )
    }

    /// Call only after the request cell's begin() succeeded. Launches, hands
    /// the streams to the caller, and after a stop wake-up requests the root
    /// stop and still awaits the supervisor, so the result always follows an
    /// observed reap and drain (D-7). `Err` only when the supervisor itself
    /// failed, which leaves no facts to map: the host then fails closed
    /// (decision 2), so that request never maps to a terminal here.
    pub(crate) async fn run(
        self,
        stop: &Notify,
    ) -> Result<(ProcessTerminal, Option<ProcessFacts>), EngineError> {
        let Self {
            spec,
            timeout,
            protocol,
            output,
            #[cfg(test)]
            fail_supervisor,
        } = self;
        let mut handle =
            match SubprocessExecutor::spawn_bounded_redacted(&spec, timeout, protocol).await {
                Ok(handle) => handle,
                // Dropping `output` tells the caller nothing was launched.
                Err(_) => return Ok((ProcessTerminal::LaunchFailed, None)),
            };
        if let (Some(stdout), Some(stderr)) = (handle.take_stdout(), handle.take_stderr()) {
            // A caller that dropped its ProcessOutput only loses the display.
            let _ = output.send((stdout, stderr));
        }
        #[cfg(test)]
        if let Some(trigger) = fail_supervisor {
            trigger.notified().await;
            handle.abort_supervisor();
        }
        let completion = tokio::select! {
            completion = handle.wait() => completion,
            () = stop.notified() => {
                handle.request_root_stop();
                handle.wait().await
            }
        };
        let facts = completion
            .map(|completion| ProcessFacts::from(completion.as_ref()))
            .map_err(|error| EngineError::WorkFailed(error.to_string()))?;
        Ok((terminal(&facts), Some(facts)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::ErrorKind;

    const DENIED: ErrorKind = ErrorKind::PermissionDenied;

    fn natural(code: Option<i32>) -> ProcessFacts {
        ProcessFacts {
            exit_code: code,
            stop_reason: None,
            root_wait_observed: true,
            root_reaped: true,
            descendant_cleanup_verified: true,
            io_error: None,
            protocol_error: None,
            stdout: StreamStats::default(),
            stderr: StreamStats::default(),
        }
    }

    fn stop(reason: StopReason, verified: bool) -> ProcessFacts {
        ProcessFacts {
            stop_reason: Some(reason),
            descendant_cleanup_verified: verified,
            ..natural(None)
        }
    }

    fn failed(facts: ProcessFacts, operation: IoOperation) -> ProcessFacts {
        ProcessFacts {
            io_error: Some(IoFailure {
                operation,
                kind: DENIED,
            }),
            ..facts
        }
    }

    const REASONS: [StopReason; 4] = [
        StopReason::Requested,
        StopReason::Timeout,
        StopReason::Protocol,
        StopReason::Io,
    ];
    const CLEANUP_OPERATIONS: [IoOperation; 3] = [
        IoOperation::JobStop,
        IoOperation::JobDrain,
        IoOperation::GroupStop,
    ];

    #[test]
    fn natural_exit_is_exited_with_its_code() {
        for code in [Some(0), Some(7), None] {
            assert_eq!(terminal(&natural(code)), ProcessTerminal::Exited { code });
        }
        // Unix before 2.2 never verifies cleanup; a natural exit is still one.
        let unix = ProcessFacts {
            descendant_cleanup_verified: false,
            ..natural(Some(0))
        };
        assert_eq!(terminal(&unix), ProcessTerminal::Exited { code: Some(0) });
    }

    #[test]
    fn stop_with_verified_cleanup_is_stopped() {
        for reason in REASONS {
            assert_eq!(
                terminal(&stop(reason, true)),
                ProcessTerminal::Stopped { reason }
            );
        }
    }

    #[test]
    fn unix_style_unverified_stop_is_cleanup_unverified() {
        for reason in REASONS {
            assert_eq!(
                terminal(&stop(reason, false)),
                ProcessTerminal::CleanupUnverified {
                    reason: Some(reason)
                }
            );
        }
    }

    #[test]
    fn cleanup_failure_is_never_stopped() {
        for operation in CLEANUP_OPERATIONS {
            for reason in REASONS {
                // Even a (contradictory) verified flag cannot outrank the failure.
                for verified in [true, false] {
                    assert_eq!(
                        terminal(&failed(stop(reason, verified), operation)),
                        ProcessTerminal::CleanupUnverified {
                            reason: Some(reason)
                        },
                        "{operation:?} after {reason:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn cleanup_failure_after_a_natural_exit_is_not_exited() {
        for operation in CLEANUP_OPERATIONS {
            let facts = ProcessFacts {
                descendant_cleanup_verified: false,
                ..failed(natural(Some(0)), operation)
            };
            assert_eq!(
                terminal(&facts),
                ProcessTerminal::CleanupUnverified { reason: None },
                "{operation:?}"
            );
        }
    }

    #[test]
    fn transport_failures_follow_their_stop_reason() {
        // Read, root-wait and root-stop failures are not descendant-cleanup
        // failures; the stop reason and verification flag decide.
        for operation in [
            IoOperation::StdoutRead,
            IoOperation::StderrRead,
            IoOperation::RootWait,
            IoOperation::RootStop,
        ] {
            assert_eq!(
                terminal(&failed(stop(StopReason::Io, true), operation)),
                ProcessTerminal::Stopped {
                    reason: StopReason::Io
                }
            );
            assert_eq!(
                terminal(&failed(stop(StopReason::Io, false), operation)),
                ProcessTerminal::CleanupUnverified {
                    reason: Some(StopReason::Io)
                }
            );
        }
    }
}
