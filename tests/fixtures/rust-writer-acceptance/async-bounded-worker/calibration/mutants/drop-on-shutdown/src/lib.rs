//! A single-threaded background job worker with a bounded queue.
//!
//! `capacity` is the number of admitted jobs waiting in the queue. The job the
//! worker is currently executing has left the queue and does not count.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

/// A unit of work handed to the pool's handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub id: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitError {
    /// The queue already holds `capacity` waiting jobs.
    Full,
    /// `close` or `shutdown` has been called; no new jobs are admitted.
    ShuttingDown,
}

/// What happened over the pool's lifetime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShutdownReport {
    /// Jobs the handler ran.
    pub executed: usize,
    /// `submit` calls rejected with `SubmitError::ShuttingDown`.
    pub rejected_after_shutdown: usize,
}

/// Shared between request threads (for example behind an `Arc`), so it is
/// `Send + Sync` and `submit` takes `&self`.
pub struct WorkerPool {
    sender: SyncSender<Job>,
    closed: Arc<AtomicBool>,
    rejected_after_shutdown: AtomicUsize,
    worker: JoinHandle<usize>,
}

impl WorkerPool {
    /// Starts one worker thread that runs `handler` for each admitted job.
    pub fn start<F>(capacity: usize, handler: F) -> WorkerPool
    where
        F: Fn(Job) + Send + 'static,
    {
        // The channel buffer is the queue: a job leaves it when the worker takes it.
        let (sender, receiver) = mpsc::sync_channel::<Job>(capacity);
        let closed = Arc::new(AtomicBool::new(false));
        let worker_closed = Arc::clone(&closed);
        let worker = thread::spawn(move || {
            let mut executed = 0;
            for job in receiver {
                handler(job);
                executed += 1;
                // Stops as soon as the pool closes, abandoning queued jobs.
                if worker_closed.load(Ordering::SeqCst) {
                    break;
                }
            }
            executed
        });
        WorkerPool {
            sender,
            closed,
            rejected_after_shutdown: AtomicUsize::new(0),
            worker,
        }
    }

    /// Admits `job` without blocking the caller.
    pub fn submit(&self, job: Job) -> Result<(), SubmitError> {
        if self.closed.load(Ordering::SeqCst) {
            self.rejected_after_shutdown.fetch_add(1, Ordering::SeqCst);
            return Err(SubmitError::ShuttingDown);
        }
        match self.sender.try_send(job) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(SubmitError::Full),
            Err(TrySendError::Disconnected(_)) => Err(SubmitError::ShuttingDown),
        }
    }

    /// Stops admitting new jobs. Jobs already admitted still run.
    pub fn close(&self) {
        self.closed.store(true, Ordering::SeqCst);
    }

    /// Closes the pool, runs every admitted job, waits for the worker, and reports.
    pub fn shutdown(self) -> ShutdownReport {
        self.close();
        let WorkerPool {
            sender,
            rejected_after_shutdown,
            worker,
            ..
        } = self;
        drop(sender);
        let executed = worker.join().expect("worker thread panicked");
        ShutdownReport {
            executed,
            rejected_after_shutdown: rejected_after_shutdown.into_inner(),
        }
    }
}
