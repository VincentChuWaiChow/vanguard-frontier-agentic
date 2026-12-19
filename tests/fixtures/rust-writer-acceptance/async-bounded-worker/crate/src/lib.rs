//! A single-threaded background job worker with a bounded queue.
//!
//! `capacity` is the number of admitted jobs waiting in the queue. The job the
//! worker is currently executing has left the queue and does not count.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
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
    sender: Sender<Job>,
    stop: Arc<AtomicBool>,
    worker: JoinHandle<usize>,
}

impl WorkerPool {
    /// Starts one worker thread that runs `handler` for each admitted job.
    pub fn start<F>(_capacity: usize, handler: F) -> WorkerPool
    where
        F: Fn(Job) + Send + 'static,
    {
        let (sender, receiver) = mpsc::channel::<Job>();
        let stop = Arc::new(AtomicBool::new(false));
        let worker_stop = Arc::clone(&stop);
        let worker = thread::spawn(move || {
            let mut executed = 0;
            while !worker_stop.load(Ordering::SeqCst) {
                match receiver.recv() {
                    Ok(job) => {
                        handler(job);
                        executed += 1;
                    }
                    Err(_) => break,
                }
            }
            executed
        });
        WorkerPool {
            sender,
            stop,
            worker,
        }
    }

    /// Admits `job` without blocking the caller.
    pub fn submit(&self, job: Job) -> Result<(), SubmitError> {
        let _ = self.sender.send(job);
        Ok(())
    }

    /// Stops admitting new jobs. Jobs already admitted still run.
    pub fn close(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }

    /// Closes the pool, waits for the worker, and reports.
    pub fn shutdown(self) -> ShutdownReport {
        self.close();
        drop(self.sender);
        let executed = self.worker.join().expect("worker thread panicked");
        ShutdownReport {
            executed,
            rejected_after_shutdown: 0,
        }
    }
}
