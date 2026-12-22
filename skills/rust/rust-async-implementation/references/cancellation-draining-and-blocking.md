# Cancellation-safe loops, shutdown drain, and moving blocking work

## 1. Failure this addresses

A service is told to stop (SIGTERM, deploy, test teardown) and one of three things happens:
a `select!` loop silently drops half a frame or a queued item and the stream is corrupted
afterwards; accepted work is abandoned because workers exit as soon as a flag flips; or the
shutdown hangs because a blocking call occupies a runtime worker or a thread that never
observes the stop signal. The misleading success signals: the process exits with code 0, the
happy-path test passes, and the loss shows only as a missing record or a protocol error on the
next connection. This guide is the edit that makes each loop cancel-safe, each shutdown a
close-drain-join sequence with a deadline, and each blocking call run somewhere it cannot
starve async work.

## 2. Applicability

- Rust 1.100.1 std; tokio 1.54.2 (`rt`, `sync`, `macros`, `time`); tokio-util 0.7.20 (`rt` for
  `TaskTracker`, `CancellationToken` in `sync`). Re-check against the lockfile.
- Trigger: a `select!` inside a loop; a `JoinHandle` that is dropped or only `abort()`ed; a
  shutdown path that sets a flag and returns; a `std::fs`, `std::thread::sleep`, synchronous
  driver or heavy compute call inside an `async fn`; worker threads that block on `recv()`.
- Exclusion: deciding whether an external effect is idempotent after a timeout is a different
  problem owned by the reviewer-side guidance; this guide covers local queue and task state.

## 3. Invariant

After shutdown is requested, (a) no item that was accepted is silently dropped: it either ran
or is reported as not run, (b) no future in a `select!` loop loses progress when another
branch wins, and (c) shutdown finishes within a stated deadline or reports which tasks it
stopped waiting for. Owner: the component that owns the queue and spawns its workers.

## 4. Decision procedure

1. List every `select!` and every cancellation point. For each branch future, look it up
   against the documented lists. `mpsc::Receiver::recv` and `AsyncReadExt::read` are cancel
   safe; `read_exact`, `read_to_end`, `read_to_string`, `write_all`, `Mutex::lock`,
   `Semaphore::acquire` are not [RS-AIMP-E14] [RS-AIMP-E15]. A branch not on any list: apply
   the definition, "dropping and recreating it must be a no-op" [RS-AIMP-E14].
2. For a non-cancel-safe branch, choose one: keep the partial state outside the future
   (accumulate into a buffer you own using the cancel-safe call), move the whole operation
   into its own task and `select!` on its `JoinHandle`, or accept the loss only on the
   terminal shutdown path, which the docs name as often acceptable [RS-AIMP-E14].
3. Choose the stop signal. A `CancellationToken` is cancel safe to await and its
   `cancel()` wakes every waiter, including ones that start waiting later [RS-AIMP-E16]. A bare
   `AtomicBool` wakes nobody; a loop parked in `recv().await` never rereads it.
4. Choose the drain rule. `Receiver::close()` refuses new sends and keeps buffered ones;
   call `recv` until `None` to see all of them, and know that a live `Permit` keeps `recv` from
   returning `None` [RS-AIMP-E11]. Decide per item: run it, or record it as not run.
5. Choose the wait. Track every spawned task in a `TaskTracker`, call `close()`, then `wait()`
   under `timeout`; `wait` needs both closed and empty [RS-AIMP-E17]. On a plain thread use
   `join` [RS-AIMP-E06], and for a deadline use `recv_timeout` on a completion channel
   [RS-AIMP-E05], because `join` itself has no timeout.
6. Classify each call in async code: finishes quickly and yields (leave), blocking or long
   compute (move to `spawn_blocking`, bounded by a semaphore), long-lived (dedicated thread)
   [RS-AIMP-E12]. Stop and report if the blocking call's duration is unknown.

## 5. Defective case

```rust
async fn run(mut rx: Receiver<Job>, mut sock: TcpStream, stop: Arc<AtomicBool>) {
    let mut hdr = [0u8; 8];
    loop {
        tokio::select! {
            r = sock.read_exact(&mut hdr) => { handle_frame(r, &hdr).await; }
            Some(job) = rx.recv() => { std::fs::write(&job.path, &job.data).unwrap(); }
        }
        if stop.load(Ordering::Relaxed) { break; }
    }
}
```

Mechanisms: (1) `read_exact` is a `select!` branch; when `recv` wins mid-header the future is
dropped with some bytes already consumed, so the next iteration starts mid-frame
[RS-AIMP-E15]. (2) `std::fs::write` blocks the worker for the whole write [RS-AIMP-E12].
(3) The flag is checked only after a branch completes; an idle loop never exits, and a loop
that exits drops `rx` with buffered jobs unread, silently losing them [RS-AIMP-E11].

## 6. Corrected approach

```rust
async fn run(mut rx: Receiver<Job>, mut sock: TcpStream, stop: CancellationToken, io: Arc<Semaphore>,
             tracker: TaskTracker) {
    let mut hdr = [0u8; 8]; let mut filled = 0;            // partial state lives outside the future
    loop {
        tokio::select! {
            _ = stop.cancelled() => break,
            r = sock.read(&mut hdr[filled..]) => match r {  // cancel-safe call
                Ok(0) if filled == 0 => break,               // peer closed between frames
                Ok(0) => { report_truncated(filled); break } // closed mid-header: not a frame
                Ok(n) => {
                    filled += n;
                    if filled == hdr.len() { handle_frame(&hdr).await; filled = 0; }
                }
                Err(e) => { report_io(e); break }            // a failed socket is not retried
            },
            Some(job) = rx.recv() => {
                let p = io.clone().acquire_owned().await.unwrap();
                tracker.spawn_blocking(move || { let _p = p; write_job(job) }); // tracked, not detached
            }
        }
    }
    rx.close();                                              // refuse new, keep buffered
    while let Some(job) = rx.recv().await { record_not_run(job); } // or run them: decide per step 4
}
```

Edit steps: (1) replace the flag with a cloned `CancellationToken` passed into each worker;
(2) replace the `read_exact` branch with the cancel-safe `read` into a buffer owned by the
loop, tracked by `filled`, and end the loop on `Ok(0)` or an error instead of reading again:
`Ok(0)` into a non-empty buffer means end of file, so a loop that treats it as "no bytes yet"
spins on a closed socket; end of file with bytes already in `hdr` is a truncated frame to
report, and an error is reported, not retried [RS-AIMP-E19]; (3) run blocking calls through the same `TaskTracker` with
`tracker.spawn_blocking`, acquiring the permit before spawning, and spawn workers through it
too: a plain `spawn_blocking` whose handle is dropped is detached, so the tracker could read
empty while a write still runs [RS-AIMP-E20]; (4) at shutdown call
`token.cancel()`, `tracker.close()`, then `timeout(deadline, tracker.wait()).await`; (5) on
timeout report the tracked count from `tracker.len()` rather than pretending completion
[RS-AIMP-E17]. Note `acquire_owned` inside a `select!` arm body is not itself raced, so it is
not cancelled by another branch [RS-AIMP-E14]. Costs: one more state variable per loop; a
drain deadline that must be chosen. Remaining assumption: a started `spawn_blocking` task cannot
be aborted [RS-AIMP-E13], so the deadline bounds the wait, not the work.

For std threads the same shape is: drop every `SyncSender` (or send a sentinel), the worker
loops on `recv()` until it returns `Err`, processes each remaining item, then exits, and the
owner calls `join()` and treats `Err` as a worker panic to report [RS-AIMP-E05] [RS-AIMP-E06].

## 7. Validation steps and expected behaviour

1. Cancel-safety probe: drive the loop with a fake stream that yields the 8-byte header in
   two chunks and a job that arrives between them. Assert one intact frame. The defective
   version produces a frame with a wrong length or an `UnexpectedEof` on the next read.
2. Drain probe: enqueue N jobs while the consumer is parked, trigger shutdown, release it.
   Assert `ran + recorded_not_run == N` with no duplicates. Defective: fewer than N.
3. Idle shutdown probe: start the loop with nothing to do, cancel, and assert it exits within a
   short `timeout`; a flag-only loop hangs and the test fails by timeout, not by hanging.
4. Blocking probe: run a `spawn_blocking` job that holds a gate, and concurrently assert a
   short `tokio::time::timeout` async probe still completes. Blocking inline fails this.
5. Deadline probe: hold one blocking job past the deadline; assert `wait()` times out and the
   reported unfinished count is 1.
6. `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`. Run probes 2 and 3 in a loop
   (`for i in 1..200`) in one test to widen the race window; this raises confidence and does
   not prove absence of races.

## 8. Valid and ambiguous cases

- Valid: `read_exact` inside `select!` where the losing branch ends the connection anyway,
  such as a terminal shutdown; the docs say cancelling a non-cancel-safe future "is not
  necessarily wrong" there [RS-AIMP-E14].
- Valid: `JoinSet` for a small fixed batch you will join to the end; `TaskTracker` is for
  long-lived spawning where results are not collected, because a `JoinSet` retains every
  output until joined [RS-AIMP-E18].
- Ambiguous: a `spawn_blocking` closure that loops until a flag. If it is long-lived it
  belongs on a dedicated thread [RS-AIMP-E12]; the resolving fact is whether it is bounded
  in time.

## 9. Recovery implications

Containment: if the drain deadline expires, log the not-run items by id before exit so
operators can replay them; an in-memory queue otherwise loses them (design judgment).
Compatibility: changing a loop from `read_exact` to buffered `read` does not change the wire
format; changing shutdown from "return immediately" to "drain with deadline" delays process
exit, which can collide with an orchestrator's kill grace period. Rollback is a code revert
with no data migration. Forward repair for a connection that already saw a torn frame is to
close it and let the peer reconnect; do not resynchronize in place.

## 10. Sources and evidence limits

- `select!` cancel-safety lists and definition: [RS-AIMP-E14] [RS-AIMP-E15]. Token and
  tracker behaviour: [RS-AIMP-E16] [RS-AIMP-E17] [RS-AIMP-E18]. `close()` drain semantics:
  [RS-AIMP-E11]. Abort and blocking limits: [RS-AIMP-E12] [RS-AIMP-E13]. std joins and waits:
  [RS-AIMP-E05] [RS-AIMP-E06].
- Context7 corroborated the `read_exact` and `select!` passages; docs.rs (tokio 1.54.2) is the
  authority cited. The lists are documented as non-exhaustive.
- Whether a given async database driver rolls back on future drop is unverified and not
  claimed. The drain deadline value is design judgment.
