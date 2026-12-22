pub mod bounded;
pub mod executor;
pub mod program;
pub mod signal;
pub mod stream;
#[cfg(windows)]
pub mod windows;

use std::time::{Duration, Instant};

use tokio::process::Child;
use tokio::sync::mpsc;

#[allow(unused_imports)]
pub use executor::SubprocessExecutor;
#[allow(unused_imports)]
pub use stream::{OutputLine, OutputStream};

/// Handle to a running subprocess with streaming output capture.
pub struct SubprocessHandle {
    child: Child,
    stdout_rx: mpsc::Receiver<OutputLine>,
    stderr_rx: mpsc::Receiver<OutputLine>,
    start_time: Instant,
    timeout: Duration,
    finished: bool,
    exit_code: Option<i32>,
    #[cfg(windows)]
    job: windows::WindowsJob,
}

impl SubprocessHandle {
    pub(crate) fn new(
        child: Child,
        stdout_rx: mpsc::Receiver<OutputLine>,
        stderr_rx: mpsc::Receiver<OutputLine>,
        timeout: Duration,
        #[cfg(windows)] job: windows::WindowsJob,
    ) -> Self {
        Self {
            child,
            stdout_rx,
            stderr_rx,
            start_time: Instant::now(),
            timeout,
            finished: false,
            exit_code: None,
            #[cfg(windows)]
            job,
        }
    }

    /// Cancel the subprocess by sending SIGTERM, then SIGKILL if needed.
    ///
    /// On Windows, terminate every process in the subprocess's Job Object even
    /// when the root has already exited, since its descendants may not have;
    /// then require the root reaped and the job observed empty. An unobserved
    /// cleanup is an error, never a clean cancel.
    pub async fn cancel(&mut self) -> anyhow::Result<()> {
        #[cfg(windows)]
        {
            signal::terminate_job_tree(&mut self.child, &self.job).await?;
            self.finished = true;
        }
        #[cfg(not(windows))]
        if !self.finished {
            signal::graceful_kill(&mut self.child).await?;
            self.finished = true;
        }
        Ok(())
    }

    /// Try to receive the next stdout line without blocking.
    pub fn try_recv_stdout(&mut self) -> Option<OutputLine> {
        self.stdout_rx.try_recv().ok()
    }

    /// Try to receive the next stderr line without blocking.
    pub fn try_recv_stderr(&mut self) -> Option<OutputLine> {
        self.stderr_rx.try_recv().ok()
    }

    /// Returns true if the subprocess is still running.
    pub fn is_running(&self) -> bool {
        !self.finished
    }

    /// The Job Object that contains this subprocess and its descendants.
    #[cfg(windows)]
    pub fn job(&self) -> &windows::WindowsJob {
        &self.job
    }

    /// Returns the exit code if the subprocess has finished.
    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    /// Check if the subprocess has exceeded its timeout (synchronous check).
    /// This does not kill the process; it only checks the elapsed time.
    pub fn is_timed_out(&self) -> bool {
        !self.finished && self.start_time.elapsed() > self.timeout
    }

    /// Non-blocking check if the subprocess has exited.
    /// If it has, sets `finished` and `exit_code` and returns true.
    /// This allows synchronous tick loops to detect completion.
    ///
    /// On Windows this observes only the root, never the Job Object: a caller
    /// that polls the exit and then drops the handle without [`Self::wait`] or
    /// [`Self::cancel`] leaves any surviving descendant to the job's
    /// kill-on-close, which nothing observes. Only those two observe the job
    /// empty: its accounting counts no active process and every member pinned
    /// before the stop or on any poll of the observation is signalled. A
    /// member that leaves the accounting before the first pin, or is created
    /// and exits between two polls, is seen only through the count. The TUI's
    /// tick loop hands each finished handle to `wait()` and each timed-out one
    /// to `cancel()` (when an async runtime is running).
    pub fn try_poll_exit(&mut self) -> bool {
        if self.finished {
            return true;
        }
        match self.child.try_wait() {
            Ok(Some(status)) => {
                self.finished = true;
                self.exit_code = Some(status.code().unwrap_or(-1));
                true
            }
            _ => false,
        }
    }

    /// Check if the subprocess has exceeded its timeout.
    /// Returns true if timed out (and kills the process).
    pub async fn check_timeout(&mut self) -> bool {
        if self.finished {
            return false;
        }
        if self.start_time.elapsed() > self.timeout {
            if let Err(error) = self.cancel().await {
                tracing::warn!(
                    error = %error,
                    "cancelling the timed-out subprocess did not complete its cleanup"
                );
            }
            self.finished = true;
            true
        } else {
            false
        }
    }

    /// Wait for the subprocess to complete and return its exit code.
    ///
    /// On Windows, once the root is reaped (here or by an earlier
    /// [`Self::try_poll_exit`]), descendants still in the Job Object outlived
    /// it: the job is terminated, and the job must be observed empty within
    /// JOB_EMPTY_BOUND. A cleanup that fails or is not observed is an `Err`,
    /// never the exit code (design D7).
    pub async fn wait(&mut self) -> anyhow::Result<i32> {
        let code = match self.exit_code {
            Some(code) => code,
            None => {
                let status = self.child.wait().await?;
                self.finished = true;
                let code = status.code().unwrap_or(-1);
                self.exit_code = Some(code);
                code
            }
        };
        #[cfg(windows)]
        self.drain_job_after_root().await?;
        Ok(code)
    }

    /// Terminate any job member that outlived the reaped root, then require
    /// the job observed empty within JOB_EMPTY_BOUND.
    #[cfg(windows)]
    async fn drain_job_after_root(&self) -> anyhow::Result<()> {
        use windows::{JOB_EMPTY_BOUND, JOB_TERMINATE_EXIT_CODE};

        // A failed query is not proof of an empty job: terminate anyway, and
        // let the bounded observation below report it.
        if !matches!(self.job.active_processes(), Ok(0)) {
            self.job.terminate(JOB_TERMINATE_EXIT_CODE).map_err(|e| {
                anyhow::anyhow!("cannot stop descendants that outlived the root: {e}")
            })?;
        }
        self.job
            .wait_empty(JOB_EMPTY_BOUND)
            .await
            .map_err(|e| anyhow::anyhow!("job cleanup after the root exited not observed: {e}"))
    }
}
