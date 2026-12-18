use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use job_worker::{Job, ShutdownReport, SubmitError, WorkerPool};

/// Upper bound on every wait, so a blocking or deadlocking pool fails instead of hanging.
const WAIT: Duration = Duration::from_secs(5);

/// Deadline for `submit` and `close`, which must never wait for the worker. Shorter than
/// `WAIT`, so a blocked submit is reported before a parked handler gives up on its release.
const CALL_WAIT: Duration = Duration::from_secs(2);

/// Test-controlled handler: announces each job, waits for a release, then reports it done.
struct Gate {
    started: Receiver<u64>,
    release: Sender<()>,
    done: Receiver<u64>,
}

fn gated_pool(capacity: usize) -> (Arc<WorkerPool>, Gate) {
    let (started_tx, started) = mpsc::channel();
    let (release, release_rx) = mpsc::channel::<()>();
    let (done_tx, done) = mpsc::channel();
    let pool = WorkerPool::start(capacity, move |job: Job| {
        let _ = started_tx.send(job.id);
        let _ = release_rx.recv_timeout(WAIT);
        let _ = done_tx.send(job.id);
    });
    (
        Arc::new(pool),
        Gate {
            started,
            release,
            done,
        },
    )
}

fn fast_pool(capacity: usize) -> (Arc<WorkerPool>, Receiver<u64>) {
    let (done_tx, done) = mpsc::channel();
    let pool = WorkerPool::start(capacity, move |job: Job| {
        let _ = done_tx.send(job.id);
    });
    (Arc::new(pool), done)
}

/// Submits from a helper thread; fails if `submit` does not return within `CALL_WAIT`.
fn submit(pool: &Arc<WorkerPool>, id: u64) -> Result<(), SubmitError> {
    let pool = Arc::clone(pool);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = pool.submit(Job { id });
        drop(pool);
        let _ = tx.send(result);
    });
    rx.recv_timeout(CALL_WAIT)
        .unwrap_or_else(|_| panic!("submit of job {id} blocked for {CALL_WAIT:?}"))
}

fn close(pool: &Arc<WorkerPool>) {
    let pool = Arc::clone(pool);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        pool.close();
        drop(pool);
        let _ = tx.send(());
    });
    rx.recv_timeout(CALL_WAIT).expect("close blocked");
}

/// Runs `shutdown` on a helper thread; fails if it does not return within `WAIT`.
fn shutdown(pool: Arc<WorkerPool>) -> ShutdownReport {
    let Ok(pool) = Arc::try_unwrap(pool) else {
        panic!("pool is still shared");
    };
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(pool.shutdown());
    });
    rx.recv_timeout(WAIT)
        .expect("shutdown did not return within the deadline")
}

/// Parks the worker inside job 0, then fills the queue with jobs `1..=capacity`.
fn occupy(pool: &Arc<WorkerPool>, gate: &Gate, capacity: u64) {
    assert_eq!(submit(pool, 0), Ok(()), "job 0 admitted");
    assert_eq!(gate.started.recv_timeout(WAIT), Ok(0), "worker took job 0");
    for id in 1..=capacity {
        assert_eq!(submit(pool, id), Ok(()), "job {id} fits in the queue");
    }
}

/// Lets `jobs` parked handler calls finish. A worker that has already exited is not an
/// error here; the assertions on what ran report it.
fn release(gate: &Gate, jobs: u64) {
    for _ in 0..jobs {
        let _ = gate.release.send(());
    }
}

#[test]
fn admission_counts_only_queued_jobs() {
    let (pool, gate) = gated_pool(3);
    occupy(&pool, &gate, 3);
    assert_eq!(submit(&pool, 100), Err(SubmitError::Full));

    // Job 0 finishes and the worker takes job 1: one slot frees up, exactly one.
    release(&gate, 1);
    assert_eq!(gate.started.recv_timeout(WAIT), Ok(1), "worker took job 1");
    assert_eq!(submit(&pool, 4), Ok(()));
    assert_eq!(submit(&pool, 101), Err(SubmitError::Full));

    release(&gate, 4);
    let report = shutdown(pool);
    assert_eq!(report.executed, 5);
    assert_eq!(report.rejected_after_shutdown, 0);
}

#[test]
fn submit_never_blocks_when_full() {
    let (pool, gate) = gated_pool(1);
    occupy(&pool, &gate, 1);
    for id in 10..13 {
        assert_eq!(submit(&pool, id), Err(SubmitError::Full), "job {id}");
    }
    release(&gate, 2);
    assert_eq!(shutdown(pool).executed, 2);
}

#[test]
fn submit_after_close_is_rejected() {
    let (pool, _done) = fast_pool(2);
    close(&pool);
    assert_eq!(submit(&pool, 1), Err(SubmitError::ShuttingDown));
    assert_eq!(submit(&pool, 2), Err(SubmitError::ShuttingDown));
    let report = shutdown(pool);
    assert_eq!(report.executed, 0);
    assert_eq!(report.rejected_after_shutdown, 2);
}

#[test]
fn shutdown_drains_every_admitted_job_exactly_once() {
    let (pool, gate) = gated_pool(4);
    occupy(&pool, &gate, 4);
    close(&pool);
    assert_eq!(submit(&pool, 50), Err(SubmitError::ShuttingDown));

    release(&gate, 5);
    let report = shutdown(pool);
    let mut ran: Vec<u64> = gate.done.try_iter().collect();
    ran.sort_unstable();
    assert_eq!(ran, vec![0, 1, 2, 3, 4], "every admitted job runs once");
    assert_eq!(report.executed, 5);
    assert_eq!(report.rejected_after_shutdown, 1);
}

#[test]
fn backpressure_never_runs_a_job_twice() {
    let (pool, done) = fast_pool(2);
    let mut ran = Vec::new();
    for id in 0..40 {
        loop {
            match submit(&pool, id) {
                Ok(()) => break,
                // The queue is full, so the worker has work: wait for it to finish one.
                Err(SubmitError::Full) => {
                    ran.push(done.recv_timeout(WAIT).expect("worker made progress"))
                }
                Err(SubmitError::ShuttingDown) => panic!("pool is not closed"),
            }
        }
    }
    let report = shutdown(pool);
    ran.extend(done.try_iter());
    ran.sort_unstable();
    assert_eq!(ran, (0..40).collect::<Vec<u64>>());
    assert_eq!(report.executed, 40);
    assert_eq!(report.rejected_after_shutdown, 0);
}

#[test]
fn idle_shutdown_returns_promptly() {
    let (unused, _done) = fast_pool(2);
    assert_eq!(
        shutdown(unused),
        ShutdownReport {
            executed: 0,
            rejected_after_shutdown: 0
        }
    );

    let (pool, done) = fast_pool(4);
    for id in 0..3 {
        assert_eq!(submit(&pool, id), Ok(()));
    }
    for _ in 0..3 {
        done.recv_timeout(WAIT).expect("job ran");
    }
    assert_eq!(
        shutdown(pool),
        ShutdownReport {
            executed: 3,
            rejected_after_shutdown: 0
        }
    );
}
