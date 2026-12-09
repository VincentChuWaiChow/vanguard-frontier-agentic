# Bounded concurrency, blocking work, and shutdown

## 1. Failure this addresses

A service that "limits concurrency" still runs out of memory under load. Or a deadline is
missed because a CPU-bound future never yields. Or shutdown hangs on work that cannot be
cancelled. The common cause is that a limit was placed on one resource and assumed to bound
another.

Decision supported: **which resource is actually bounded, by what mechanism, and what happens
to work that is admitted but not yet running, or running but not cancellable?**

## 2. Applicability

- Tokio `Semaphore`, `mpsc` channels, `JoinSet`, `spawn_blocking`, `time::timeout`. The facts
  below were verified against `docs.rs/tokio/latest` (floating "latest"). Check them against
  the locked version before treating them as project facts.
- `std::sync::Mutex` and `parking_lot` held across `.await` are in scope as a starvation and
  deadlock risk. Lock-free and atomics *soundness* belongs to `rust-unsafe-ffi-soundness-agent`.
  Exhaustive interleaving checks belong to `rust-verification-agent`.

## 3. Invariant

For every queue, channel, task set, and permit pool, the review can name four things:
(1) the admission rule, (2) where waiting work is stored and the bound on that storage,
(3) the constrained resource the limit protects, and (4) what an overloaded caller is told.
If any of the four cannot be named, the system is unbounded at that point.

## 4. Decision procedure

1. **List the stores.** Channel buffers, `Vec`/`VecDeque` of pending jobs, `JoinSet`s, tasks
   parked on `Semaphore::acquire`, the runtime's blocking-thread queue.
2. **For each store, find its bound.** An `unbounded_channel` has none except process memory.
   Its `send` succeeds while the receiver is open, and exhausting memory aborts the
   process [RS-ASY-E06]. Tasks waiting on a semaphore are also stored work. A semaphore bounds
   how many *hold permits*, not how many *wait*.
3. **Check where the permit is acquired.** Acquiring *before* spawning (or before `accept`)
   applies backpressure upstream. Spawning first and acquiring inside the task creates one task
   per request regardless of the limit. Cancelling a pending `acquire_owned` loses the
   waiter's place in the fair queue [RS-ASY-E07].
4. **Classify each unit of work:**
   - async and I/O bound: yields regularly;
   - async but CPU heavy: does not yield, so it starves the worker and can overrun a
     `timeout` [RS-ASY-E05];
   - blocking (`std::fs`, synchronous drivers, long hashing): belongs in `spawn_blocking` or a
     dedicated pool, and once started cannot be aborted [RS-ASY-E02].
5. **Check locks across awaits.** A `std::sync::MutexGuard` held across `.await` keeps the
   lock while the task is suspended. Any other task that calls `lock()` blocks its worker
   thread [RS-ASY-E14]. If the holder can only resume on that thread (a `current_thread`
   runtime, a `LocalSet`, or a starved worker), the two deadlock. Safe Rust permits this
   deadlock [RS-ASY-E10]. Because the guard is `!Send` [RS-ASY-E12], a future holding it
   across `.await` is rejected by `tokio::spawn`, which requires `Send` on every runtime
   flavour. The hazard therefore reaches code through `spawn_local`/`LocalSet` or
   `block_on`, not through `tokio::spawn`.
6. **Decide overload behaviour.** Reject (429/503 or `try_send` failure), shed the oldest,
   or wait with a deadline. Unbounded waiting is never the answer for user-sized input.
7. **Decide shutdown.** Name what happens to each store at shutdown. `JoinSet::abort_all`
   does not wait; drain with `join_next` until empty [RS-ASY-E08]. Runtime shutdown waits
   indefinitely for started blocking tasks. `shutdown_timeout` stops waiting but does not
   cancel them [RS-ASY-E03].

## 5. Defective case

```rust
let sem = Arc::new(Semaphore::new(64));
let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Job>();

// producer: one HTTP request = one job
async fn enqueue(tx: &UnboundedSender<Job>, job: Job) { let _ = tx.send(job); }

// consumer
while let Some(job) = rx.recv().await {
    let sem = sem.clone();
    tokio::spawn(async move {
        let _permit = sem.acquire_owned().await.unwrap();
        render_pdf(job);            // synchronous, CPU heavy, ~300 ms
    });
}
```

Findings:

- **Concurrency is bounded, the queue is not.** `send` on the unbounded channel never fails,
  so a traffic spike grows the buffer until the process aborts [RS-ASY-E06]. The 64-permit
  semaphore does not touch this store.
- **Tasks are unbounded too.** The consumer spawns a task per job before acquiring the permit.
  Thousands of tasks park on `acquire_owned`. Each holds its `Job` in memory.
- **Blocking work on an async worker.** `render_pdf` is synchronous CPU work inside an async
  task. While it runs, that worker thread polls nothing else: a blocking operation on a
  worker prevents the other tasks on that thread from running [RS-ASY-E14]. By inference
  (neither source says this about timers specifically), a `timeout` on another task sharing
  that worker can fire late.
- **The caller is never told about overload.** `let _ = tx.send(...)` discards the only error
  signal.

## 6. Corrected approach

```rust
let (tx, mut rx) = tokio::sync::mpsc::channel::<Job>(1_024);      // bounded store
// producer: refuse instead of buffering without limit
match tx.try_send(job) {
    Ok(()) => Accepted,
    Err(TrySendError::Full(_)) => Overloaded,                        // 503 + Retry-After
    Err(TrySendError::Closed(_)) => ShuttingDown,
}
// consumer: acquire before spawning, so permits gate task creation
let mut set = JoinSet::new();
while let Some(job) = rx.recv().await {
    let permit = sem.clone().acquire_owned().await?;
    set.spawn_blocking(move || { let _p = permit; render_pdf(job) });
    while let Some(res) = set.try_join_next() { record(res); } // reap finished entries
}
while let Some(res) = set.join_next().await { record(res); }    // drain after close
```

The `JoinSet` is itself a store. A finished task, and its output, stays in the set until it
is joined [RS-ASY-E15], so a long-running consumer that never joins grows the set by one entry
per job. Reaping with `try_join_next` after each spawn keeps the set close to the permit
count: the running tasks plus those that finished since the last reap (design reasoning from
the loop shape, not a documented bound).

What the review still asks for (design judgment unless measured):

- Size the channel and permit counts from a measured per-job memory and CPU cost. Ask
  `rust-performance-economics-agent` for the measurement protocol; do not invent numbers.
- Blocking-pool capacity is a runtime setting. Name it explicitly rather than relying on a
  default the reviewer has not seen.
- Shutdown takes one of two declared paths, and both begin the same way. The consumer parks
  in `rx.recv()` or in `acquire_owned()`, so put both awaits in a `select!` with a
  cancellation token, or it never sees the signal. Then call `rx.close()`: further sends fail
  [RS-ASY-E17], so `try_send` reports `ShuttingDown` instead of accepting work that may never
  run. Started blocking jobs cannot be aborted on either path [RS-ASY-E02].
  - **Drain:** after `close()`, `recv` still returns every buffered job before it returns
    `None` [RS-ASY-E17], so the loop runs the queued jobs and the job it holds, not only the
    running ones. With `try_send` producers no send permit is outstanding, so the jobs still
    to run are fixed at the close: buffered, held by the consumer, and in flight. Estimate the
    wait as `ceil(jobs remaining / m) × D` plus per-job dispatch overhead, where `m` is the
    number of these jobs guaranteed to run at once and `D` is the worst job time measured with
    `m` running. Two traps make the estimate optimistic. First, the permit count and the
    pool's thread limit only cap concurrency; neither guarantees it. The blocking pool also
    serves file-system operations, DNS lookups and stdio, and blocking tasks beyond its limit
    wait in an unbounded queue [RS-ASY-E18], so `m` is the capacity reserved for these jobs,
    not `min(permits, thread limit)`. Second, once `m` exceeds the CPU cores, CPU-bound jobs
    share them and each runs longer than it does alone. This is design arithmetic, not a
    documented guarantee: measure the drain under production-like load before trusting a
    deadline built on it.
  - **Stop:** after `close()`, keep calling `recv` until it returns `None` but run nothing:
    record each buffered job, and the held one, as not run. `abort_all` on the `JoinSet` may
    keep queued blocking tasks from starting, but is not guaranteed to [RS-ASY-E19], and
    aborted tasks stay in the set until joined [RS-ASY-E08]. Join every entry and record a
    cancelled result as not run. The wait still covers every job already running. An
    in-memory queue does not survive the process (section 9).
  - Hand the drain contract and its deadline to `rust-operational-reliability-agent`.

## 7. Validation steps and expected behaviour

| Property | Test | Expected |
|---|---|---|
| Queue is bounded | Push `capacity + 1` jobs with a stalled consumer | The last `try_send` returns `Full`; resident memory stays flat |
| Concurrency holds | Count simultaneous `render_pdf` entries with an atomic gauge | Peak equals the permit count and never exceeds it |
| No worker starvation | Run a 10 ms `timeout` probe on the async runtime while blocking jobs saturate the pool | The probe fires within its deadline plus a scheduling margin |
| Shutdown bound | Fill the channel, load the blocking pool as production does (file I/O and DNS alongside the jobs), then start shutdown with a deadline | Producers get `ShuttingDown` after the close. Drain path: every accepted job runs and drain finishes within the measured estimate. Stop path: buffered and held jobs are recorded as not run, and every `JoinSet` entry is joined. Otherwise the test reports which jobs were abandoned |

Interleaving bugs in a hand-written synchronisation primitive need Loom. Loom only sees code
that uses its replacement types, and it cannot model every relaxed-ordering
interleaving [RS-ASY-E09]. Route that work to `rust-verification-agent`.

## 8. Valid and ambiguous cases

- **Valid:** an `unbounded_channel` whose producer is itself bounded, for example a fixed set
  of N workers each sending at most one in-flight message. The bound exists, but upstream.
  Accept it if the upstream bound is shown in code, and record where.
- **Valid:** `std::sync::Mutex` used for a short critical section with no `.await` inside.
  This is often preferable to an async mutex. Do not flag the type itself.
- **Ambiguous:** CPU work of unknown size inside an async task, such as parsing a user upload.
  Whether it starves the runtime depends on input size limits owned by
  `rust-application-security-agent` (payload budgets). Report it as conditional on that limit.

## 9. Recovery implications

Jobs accepted into an in-memory queue are lost on crash. If they are business-critical,
acceptance needs durable storage, and the response must not claim completion. That is a
durability decision for the domain owner, not a concurrency fix.

## 10. Sources and evidence limits

- Unbounded channel memory behaviour: [RS-ASY-E06]. Semaphore fair queue and cancellation:
  [RS-ASY-E07]. `JoinSet::abort_all` versus drain: [RS-ASY-E08]. Finished `JoinSet` entries
  leave the set when joined; `try_join_next` reaps without waiting: [RS-ASY-E15].
- Blocking tasks cannot be aborted once started; shutdown waits for them, and
  `shutdown_timeout` does not cancel: [RS-ASY-E02] [RS-ASY-E03].
- Non-yielding futures can overrun `timeout`: [RS-ASY-E05]. Loom scope and limits:
  [RS-ASY-E09]. Deadlock is not prevented by safe Rust: [RS-ASY-E10].
- Blocking a worker thread prevents other tasks on it from running: [RS-ASY-E14]. A late
  timer on a neighbouring task is an inference from that row, not a documented guarantee.
  `std::sync::MutexGuard` is `!Send`: [RS-ASY-E12].
- A closed receiver still drains buffered messages: [RS-ASY-E17]. Blocking tasks beyond the
  pool's thread limit wait in its queue, the pool also serves file-system, DNS and stdio
  work, and Tokio documents a default for that limit: [RS-ASY-E18]. Aborting a blocking task
  that has not started may prevent it from starting, without a guarantee: [RS-ASY-E19].
  `abort_all` leaves aborted tasks in the `JoinSet` until they are joined: [RS-ASY-E08]. A
  project's runtime builder can override the limit, and no source here establishes capacity
  numbers for a given project. Treat them as configuration to read, not facts to assume.
