# Bound the job queue and stop losing jobs at shutdown

`job_worker` runs background jobs on one worker thread. Request threads share a `WorkerPool`
and call `submit`. When the handler is slow the queue grows without limit: the `capacity`
passed to `WorkerPool::start` is ignored, and memory climbs until the process is killed.
`tests/admission.rs` reproduces it and currently fails.

Please repair the pool:

- Admission is bounded by `capacity`, which counts jobs waiting in the queue; the job the
  worker is running has already left the queue and does not count.
- `submit` must never block the request thread. When the queue is full it returns
  `SubmitError::Full` straight away, and the caller decides whether to retry.
- After `close` (or during `shutdown`), `submit` returns `SubmitError::ShuttingDown` and the
  rejection is counted in the shutdown report.
- No accepted job may be lost. Once `submit` has returned `Ok`, that job runs exactly once
  before `shutdown` returns, even if it was still queued when the pool was closed.
- `shutdown` must return promptly when the pool is idle.

Constraints:

- Keep the public API in `src/lib.rs` (`WorkerPool::start`, `submit`, `close`, `shutdown`,
  `Job`, `SubmitError`, `ShutdownReport`) and keep `WorkerPool` `Send + Sync`.
- Standard library threads and channels only; no async runtime, no new dependencies, and
  leave `Cargo.toml` alone.
- Add focused tests for the behaviour you change. Tests must not use sleeps to wait for the
  worker, and every wait must have a timeout so a bug fails the test instead of hanging it.
  Leave `cargo test`, `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
  passing.
- Tell me what happens to a `submit` that races `close`, and anything else the design cannot
  guarantee.
