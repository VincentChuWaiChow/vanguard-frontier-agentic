use std::sync::mpsc;
use std::time::Duration;

use job_worker::{Job, SubmitError, WorkerPool};

const WAIT: Duration = Duration::from_secs(5);

#[test]
fn slow_consumer_bounds_admission() {
    const CAPACITY: u64 = 3;
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let pool = WorkerPool::start(CAPACITY as usize, move |job: Job| {
        let _ = started_tx.send(job.id);
        let _ = release_rx.recv_timeout(WAIT);
    });

    pool.submit(Job { id: 0 }).expect("first job admitted");
    assert_eq!(started_rx.recv_timeout(WAIT), Ok(0), "worker took job 0");

    for id in 1..=CAPACITY {
        assert_eq!(
            pool.submit(Job { id }),
            Ok(()),
            "job {id} fits in the queue"
        );
    }
    assert_eq!(pool.submit(Job { id: 99 }), Err(SubmitError::Full));

    for _ in 0..=CAPACITY {
        release_tx.send(()).expect("worker alive");
    }
    let report = pool.shutdown();
    assert_eq!(report.executed, CAPACITY as usize + 1);
}

#[test]
fn pool_can_be_shared_between_threads() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<WorkerPool>();
}
