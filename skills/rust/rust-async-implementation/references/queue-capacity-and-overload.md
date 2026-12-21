# Queue capacity and explicit overload rejection

## 1. Failure this addresses

A slow consumer (a stalled disk, a throttled downstream, a lock held too long) sits behind a
producer that keeps accepting work. Callers see `Ok` from `submit`, the queue grows until the
process is killed by the OOM killer or latency climbs to minutes, and the accepted work is lost
on that kill. The misleading success signals: every submit returns success, a unit test with a
fast consumer is green, and the channel type was changed to "bounded" while the call that feeds
it still blocks the request thread or the async worker, which is the same stall moved one layer
up. This guide is the edit: make admission bounded, make a full queue a typed answer, and prove
it with a stalled consumer.

## 2. Applicability

- Rust 1.100.1 std and tokio 1.54.2 (`mpsc`; `rt` and `sync` features). Re-check against the
  locked versions. Both std threads and tokio tasks are covered; pick the section by what the
  producer is, not by what the crate already imports.
- Trigger: a channel, `Vec`/`VecDeque`, or `JoinSet` fed from a request, event or message
  source, and any of: `mpsc::channel()` (the std unbounded one), `unbounded_channel`, a send that
  is `.await`ed or `.send(..)`ed inside a request path, or `let _ = tx.send(..)`.
- Exclusion: a producer that is itself bounded by construction (N workers, one in-flight
  message each) needs no new queue bound; record where the bound lives. Durable acceptance
  (a job must survive a crash) is a storage design and is out of scope here.

## 3. Invariant

The number of accepted-but-unfinished items never exceeds a named constant, and an item beyond
it is refused to the caller with a distinct, typed result before any side effect. Observable
failure: with the consumer parked, the `(capacity + 1)`-th submit returns `Ok` or blocks
instead of returning `Overloaded`. Owner: the module that owns the producer end of the queue.

## 4. Decision procedure

1. Find every store between acceptance and completion: the channel, local buffers the consumer
   drains into, and tasks waiting on a lock or semaphore. Run `grep -nE "unbounded_channel|mpsc::channel\(\)|VecDeque|Vec<.*Job" src` as a starting list.
   If a store has no constant bound, it is the thing to change.
2. Pick the capacity from evidence in the repository (config key, a documented limit, a
   measured per-item size). If none exists, stop: choose a named constant, mark it
   `// unmeasured`, and say so in the report. Do not invent a number and call it tuned.
3. Pick the admission call by what the caller can do when full:
   - caller can refuse (HTTP, RPC, event ingest): `try_send` / `try_reserve`, map `Full` to
     an overload result [RS-AIMP-E02] [RS-AIMP-E08];
   - caller must not lose the item and may wait: `send` with a deadline (`send_timeout` on
     tokio, or `timeout(d, tx.send(x))`), which turns a stall into `Timeout`, never an
     unbounded wait [RS-AIMP-E04];
   - caller is a blocking thread: `blocking_send` on tokio, `send` on `sync_channel`, which
     blocks the thread by design [RS-AIMP-E01].
4. Decide whether side effects precede admission. If so, reserve first (step 5 of the edit),
   otherwise a rejected item has already been half-processed.
5. Map the two failure cases separately. `Full` is retryable overload; `Disconnected`/`Closed`
   means the consumer is gone and retrying cannot help [RS-AIMP-E03].
6. Missing evidence: if the consumer's real throughput is unknown, ship the bound with the
   overload path and report that the number is a placeholder; do not claim capacity was sized.

## 5. Defective case

```rust
use std::sync::mpsc;

pub struct Queue { tx: mpsc::Sender<Job> }          // std unbounded channel

impl Queue {
    pub fn submit(&self, job: Job) -> Result<(), ()> {
        self.tx.send(job).map_err(|_| ())           // never fails while consumer exists
    }
}
```

Failure mechanism: `mpsc::channel()` has no buffer limit, so `send` succeeds whenever the
receiver is alive. A parked consumer turns every submit into an allocation. The caller has no
way to learn about overload because the only error is "receiver gone". Switching this to
`sync_channel(N)` and keeping `send` fixes the memory but makes `submit` block its caller
indefinitely, which stalls the request thread [RS-AIMP-E04]: the bound exists, the overload
signal still does not.

## 6. Corrected approach

Std threads: bounded buffer, non-blocking admission, two typed refusals.

```rust
use std::sync::mpsc::{sync_channel, SyncSender, TrySendError};

pub enum Admit { Accepted, Overloaded, ShuttingDown }

pub struct Queue { tx: SyncSender<Job> }

pub const QUEUE_CAPACITY: usize = 256; // unmeasured placeholder

impl Queue {
    pub fn submit(&self, job: Job) -> Admit {
        match self.tx.try_send(job) {
            Ok(()) => Admit::Accepted,
            Err(TrySendError::Full(_)) => Admit::Overloaded,
            Err(TrySendError::Disconnected(_)) => Admit::ShuttingDown,
        }
    }
}
```

Tokio: when work must not start unless admission is certain, reserve the slot first so a
refused item caused no side effect.

```rust
let permit = match tx.try_reserve() {            // slot guaranteed on Ok
    Ok(p) => p,
    Err(_) => return Admit::Overloaded,          // map Full vs Closed by matching the error
};
let ticket = record_accepted(&job);              // side effect only after admission
permit.send(job);                                // cannot fail for capacity
```

Dropping a `Permit` without sending returns the slot, so an early return after reserving does
not leak capacity [RS-AIMP-E09] [RS-AIMP-E10]. Edit steps: (1) change the field type to the
bounded sender; (2) change `submit` from `Result<(), ()>` to the three-way outcome and update
every caller (`cargo check` lists them); (3) delete any `let _ = tx.send` and any retry loop
that spins on `Full`; (4) when the consumer runs CPU or blocking work, give it its own bound
rather than relying on the pool [RS-AIMP-E12]. Cost: callers must handle a new outcome and
tokio's `channel(0)` panics, so capacity must be at least 1 [RS-AIMP-E07]; std's 0 is a
rendezvous channel, which is almost never the intent [RS-AIMP-E01]. Remaining assumption: the
constant is a placeholder until measured.

## 7. Validation steps and expected behaviour

Write the check before the fix, run it against the defective code, then against the fix.

1. Park the consumer on a gate it never opens (a `Barrier`, a channel it blocks on, or a
   `tokio::sync::Notify` it awaits), submit `QUEUE_CAPACITY` items, assert each is `Accepted`.
2. Submit one more: assert `Overloaded`, and assert the call returned promptly (wrap in
   `recv_timeout`/`tokio::time::timeout` with a generous bound, so a blocking `send` fails the
   test instead of hanging the suite [RS-AIMP-E05]).
3. Open the gate, drain, and assert the items come out in order and the count equals
   `QUEUE_CAPACITY`; submit again and assert `Accepted` (capacity is released).
4. Drop the receiver; assert `submit` returns `ShuttingDown`, not `Overloaded`.
5. Run `cargo test`, `cargo clippy --all-targets`, `cargo fmt --check`.

Expected: the defective version fails step 2 (`Ok` or timeout). A failure in step 3 means a
slot was leaked (a `Permit` held or forgotten). A failure in step 4 means the two errors were
merged. Limits: this proves the bound for one producer; with several producers also run the
step-2 probe from two threads and assert exactly one `Overloaded` at the boundary.

## 8. Valid and ambiguous cases

- Valid: `sync_channel(N)` with `send` where the producer is a dedicated worker thread whose
  blocking is the intended backpressure and nothing else shares that thread.
- Valid: an `unbounded_channel` carrying control messages whose producers are a fixed, small set
  with one message in flight each; show the bound in the code comment.
- Ambiguous: `tx.send(job).await` on a bounded tokio channel inside a request handler. It is
  bounded in memory but each waiting handler holds its request. The resolving fact is whether
  the handler has a deadline or the server caps concurrent handlers; if neither, treat it as
  unbounded waiting and use `try_send` or a timeout.

## 9. Recovery implications

Containment: if the change must ship before capacity is measured, ship the bound and a
metric or log line for `Overloaded` counts so the placeholder can be tuned from evidence.
Compatibility: changing `submit`'s return type breaks callers and any public API it is part of;
add the new method alongside the old one and deprecate rather than silently swapping the
meaning of `Ok`. Rollback: reverting restores unbounded growth, so revert only together with a
process memory limit. Reconciliation: items refused as `Overloaded` were never accepted, so
clients that retried need no repair; items accepted into an in-memory queue are still lost on
crash (design judgment, owned by whoever owns durability).

## 10. Sources and evidence limits

- std bounded channel and blocking `send`: [RS-AIMP-E01] [RS-AIMP-E04]; `try_send` and its error
  variants: [RS-AIMP-E02] [RS-AIMP-E03]; `recv_timeout` as a test bound: [RS-AIMP-E05].
- tokio `channel` capacity, `try_send`, `reserve`, `try_reserve`: [RS-AIMP-E07] [RS-AIMP-E08]
  [RS-AIMP-E09] [RS-AIMP-E10]. Blocking-pool limit and queueing: [RS-AIMP-E12].
- Choosing a capacity number, and what clients do on 503, are design judgment. No source here
  gives a correct capacity. Open: whether a `send_timeout`-style call exists in the locked
  tokio version was not retrieved; check the lockfile's docs before using it.
