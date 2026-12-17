# Cancellation and durable effects

## 1. Failure this addresses

A request handler reports failure to its caller while work it started can still change
durable state. The caller retries; the business effect happens twice, or happens after the
caller was told it did not. This is the most common way an async Rust service violates a
business invariant while every test passes and the compiler is satisfied: safe Rust rules
out data races, but not general race conditions or incorrect synchronization [RS-ASY-E10].

The decision this reference supports: **for a given timeout or cancellation path, what
outcome has actually been established, and what must be added before the service may
report it?**

## 2. Applicability

- Tokio runtime, any flavour. The Tokio facts below were verified against
  `docs.rs/tokio/latest` (floating "latest"), not a pinned version. Confirm the project's
  `Cargo.lock` Tokio version before treating them as facts about that project; behaviour of
  an older pinned release is **unknown** until checked against its own docs.
- Applies to `tokio::spawn`, `tokio::task::spawn_blocking`, `tokio::time::timeout`, and
  `tokio::select!`. Other executors (async-std, smol, embassy) have different task and
  cancellation semantics; this reference does not transfer to them.
- "Durable effect" means any externally observable state change: a database commit, a
  message published, a file renamed, a payment request sent, an email queued.

## 3. Invariant

Three outcomes are distinct and must never be reported as each other:

| Outcome | What it means | How it is established |
|---|---|---|
| **A. The caller stopped waiting** | A future awaiting the work was dropped or returned an error | The timeout or select branch fired |
| **B. Local work terminated** | The task that performs the work will execute no further code | Observed completion: the `JoinHandle` resolved to `Ok` or a cancelled `JoinError`, or the task is known never to have started |
| **C. The external effect was prevented or reconciled** | The durable state is known: committed exactly once, or not at all | An idempotency key, a transactional outcome check, or a reconciliation record |

A response may claim only the outcomes it has established. "Request failed" after A alone
is a false statement whenever the work can still reach its durable effect.

## 4. Decision procedure

1. **Find the effect boundary.** Name the first line after which the business effect is
   durable (the commit returns, the publish is acknowledged). Everything after the timeout
   must be judged relative to this line.
2. **Find who owns the task.** Is the `JoinHandle` held and later awaited, dropped, or moved
   into a structure such as `JoinSet`? A dropped handle *detaches* the task: it keeps
   running and its return value is lost [RS-ASY-E01].
3. **Find what the timeout cancels.** `tokio::time::timeout` drops the future it wraps
   [RS-ASY-E04]. If it wraps the work itself, the work stops at its next `.await`. If it
   wraps the `JoinHandle`, only the *waiting* stops — the spawned task is untouched.
4. **Find what abort can reach.** `abort()` on an async task cancels it at its next yield
   point; the task may still complete normally if it had already finished. `abort()` on a
   started `spawn_blocking` task has no effect [RS-ASY-E02].
5. **Decide which outcome the error path may report.** Map the code path to A, B, or C from
   section 3. If only A is established, the response must say "outcome unknown" (for
   example HTTP 202 with a status resource, or a typed `Outcome::Unknown`), not "failed".
6. **Decide the retry contract.** A caller retry is safe only if the effect is idempotent
   under a key the caller resends, or if the service reconciles before re-executing. This
   settles the local store only; whether an external provider is protected too is a
   question for `rust-domain-api-correctness-agent`.

## 5. Defective case

```rust
async fn charge(state: AppState, req: ChargeRequest) -> Result<Receipt, ApiError> {
    let db = state.db.clone();
    let handle = tokio::spawn(async move {
        let tx = db.begin().await?;
        let receipt = insert_charge(&tx, &req).await?;   // not yet durable
        tx.commit().await?;                               // <- effect boundary
        Ok::<_, DbError>(receipt)
    });

    match tokio::time::timeout(Duration::from_secs(2), handle).await {
        Ok(Ok(Ok(receipt))) => Ok(receipt),
        Ok(Ok(Err(e))) => Err(ApiError::from(e)),
        Ok(Err(join_err)) => Err(ApiError::internal(join_err)),
        Err(_elapsed) => Err(ApiError::Timeout),          // reported as failure
    }
}
```

Analysis, in order of the procedure:

- **Effect boundary:** `tx.commit().await` returning `Ok`.
- **Task ownership:** `handle` is moved into `timeout`. When the deadline elapses, `timeout`
  drops its inner future — here, the `JoinHandle` — so the task is *detached*, not
  cancelled [RS-ASY-E01] [RS-ASY-E04]. The handler holds no other handle.
- **Owned versus borrowed handle:** because the handle was passed by value, nothing remains
  that can observe or abort the task. Had the handler passed `&mut handle`, it would still
  own the task after the timeout and could abort it or await its real outcome; awaiting
  `&mut JoinHandle` is cancel safe, so the task's output is not lost [RS-ASY-E01].
- **Cancellation versus observed completion:** after `Err(_elapsed)` the handler has
  established outcome A only. The task may be before `insert_charge`, inside it, or already
  past `commit`. It is impossible to tell from this code.
- **Durable effect:** the charge can commit after the client received `Timeout`.
- **Retry:** a client retry starts a second task. Both can commit. There is no idempotency
  key and no reconciliation, so the result is a duplicate charge.

## 6. Corrected approach — and why `abort()` alone is not one

Blindly adding `handle.abort()` on timeout does not fix this:

- If the task has already passed `commit`, aborting changes nothing; the effect happened.
- If it is between `begin` and `commit`, aborting drops the transaction future. Whether the
  database rolls back depends on the driver dropping an uncommitted transaction. That is a
  claim about the specific driver and version, and it is **unknown** until checked.
- `abort()` returns immediately. It does not establish outcome B. Only awaiting the handle
  afterwards and seeing a cancelled `JoinError` or a completed value does [RS-ASY-E02].
- If the work runs in `spawn_blocking`, `abort()` has no effect once started [RS-ASY-E02].

A corrected design makes the effect idempotent and reports only what it knows:

```rust
async fn charge(state: AppState, req: ChargeRequest) -> Result<ChargeOutcome, ApiError> {
    // 1. The caller supplies the idempotency key; the DB enforces uniqueness on it and
    //    stores it with a fingerprint of the payload it was first used for.
    let key = req.idempotency_key.clone();
    // 2. Register the task with the process-level supervisor (a TaskTracker) when it is
    //    spawned, not after the timeout. Tracking travels with the spawned future, so if
    //    this handler future is dropped mid-await (client disconnect, an enclosing
    //    select!), the charge is still tracked for graceful drain.
    let mut handle = state.inflight.spawn(insert_charge_once(state.db.clone(), req));

    match tokio::time::timeout(Duration::from_secs(2), &mut handle).await {
        Ok(joined) => Ok(ChargeOutcome::Done(joined.map_err(ApiError::internal)??)),
        // 3. Stop waiting; the supervisor still tracks the task. The effect is idempotent,
        //    so letting it finish is safe and aborting gains nothing. Report what we know.
        Err(_elapsed) => Ok(ChargeOutcome::Pending { status_url: format!("/charges/{key}") }),
    }
}
```

Required properties of this design (each is a reviewable claim, not a given):

- `insert_charge_once` records the key and a payload fingerprint under a uniqueness
  constraint on the key, inside the same transaction as the charge, so a retry with the same
  key cannot create a second charge. On a key conflict it compares fingerprints: the same
  payload gets the stored receipt, a different payload gets a conflict error. A bare
  `ON CONFLICT (idempotency_key) DO NOTHING` followed by "return the stored row" hands one
  payload's receipt to another, so a changed amount is reported as charged when it never
  ran. **Design judgment**: the exact statement depends on the database.
- That uniqueness is local. When the charge is sent to an external provider, a local
  constraint cannot show the provider charged once: a crash after the provider accepts and
  before the local commit leaves the outcome unknown. Which key the provider honours, for
  how long, and who decides a pending outcome belong to `rust-domain-api-correctness-agent`.
- `inflight` is a `tokio_util::task::TaskTracker` owned by the process, not the request.
  `TaskTracker::spawn` is equivalent to `tokio::spawn(tracker.track_future(task))`, and the
  tracker counts a task until it exits [RS-ASY-E16]. `spawn` exists only with tokio-util's
  `rt` feature [RS-ASY-E16]. Tracking is therefore attached to the
  spawned future, not to the handler's `JoinHandle`. Registering *after* the timeout, as an
  earlier draft of this example did, is a defect: if the handler future is dropped while
  awaiting, the handle is dropped first, the task is detached, and drain cannot wait for it
  [RS-ASY-E01].
- At shutdown the supervisor first stops admitting requests and lets in-flight handlers
  finish, then calls `close()` and awaits `wait()`. `wait()` returns only when the tracker
  is closed and every tracked task has exited, and `close()` does not stop new spawns
  [RS-ASY-E16]. Closing while handlers still run lets `wait()` return during a brief
  closed-and-empty moment, and a charge spawned after that is never awaited. Bound the
  wait with a drain deadline, and hand drain semantics to
  `rust-operational-reliability-agent`.
- A tracker does not bound how many charges are in flight. Admission control (for example
  a semaphore permit acquired before `spawn`) is a separate, reviewable bound. **Design
  judgment.**
- The status endpoint reads the durable record by key. That record is the reconciliation
  source of truth, not task state in memory.

If the business requires that a timed-out request must *not* take effect, the design changes:
the commit must check a deadline or cancellation token inside the transaction and roll back if
it has passed. The requirement and its owner (the domain owner, `rust-domain-api-correctness-agent`)
must be named. Cancellation of local work can never retract an effect that has already
reached another system.

## 7. Validation steps and expected behaviour

Two separate properties need two separate tests:

| Property | Test | Expected |
|---|---|---|
| Waiting stops on time | Inject a store that blocks for longer than the deadline; call the handler | Handler returns `Pending` within the deadline plus a small scheduling margin |
| Work termination / effect outcome | Same injected store, released after the timeout; stop admission, then `inflight.close()` and await `inflight.wait()` | `wait()` returns only after the charge task exits; exactly one durable charge row for the key; a second request with the same key and the same payload returns the existing receipt |
| Retry safety (local scope) | Fire two concurrent requests with one key | One row; both responses reference the same receipt. External-provider effects are out of this row's reach |
| Changed payload, same key | Send a charge, then a request with the same key and a different amount | Conflict error; still one charge row; the stored receipt is not returned |
| Non-yielding work | Replace the store with CPU work that never awaits | The timeout may not fire on time. Record the observed latency; do not assume the deadline held [RS-ASY-E05] |

Use `tokio::time::pause()` and a controllable fake store, not real sleeps. Report each row
as passed, failed, or not run. A passing waiting test says nothing about the effect row.

## 8. Valid and ambiguous cases (do not reject blindly)

- **Valid:** the spawned work is a read-only cache warm-up with no durable effect. A detached
  task after timeout wastes resources but violates no business invariant. Flag it only for
  resource budget, as a low-severity finding.
- **Valid:** `timeout(d, work_future)` without a spawn, where `work_future` holds an
  uncommitted transaction that the driver is documented to roll back on drop. Cancellation at
  an `.await` before commit is then safe. The rollback-on-drop claim must cite the driver's
  documentation for the locked version; otherwise it is **unknown**.
- **Ambiguous:** the effect is an HTTP call to a third party that supports idempotency keys,
  but whether this integration sends one is not in the supplied code. Report the gap as
  unknown and ask for the client wrapper.

### Partial protocol operations cancelled mid-way

Cancellation also loses *progress*, not only outcomes. `AsyncWriteExt::write_all` and
`AsyncReadExt::read_exact` (also `read_to_end` and `read_to_string`) are documented as not
cancel safe and able to lose data [RS-ASY-E11]. If `write_all` is a `select!` branch and
another branch wins, the buffer may have been partly written, and a later `write_all` call
starts again from the beginning of its buffer [RS-ASY-E13]. For the read methods, data
already read may be lost [RS-ASY-E11].

```rust
loop {
    tokio::select! {
        r = sock.write_all(&frame) => { r?; next_frame(); }      // may write half a frame
        _ = heartbeat.tick() => { sock.write_all(PING).await?; } // interleaves into it
    }
}
```

The peer now receives a corrupt frame: half of `frame`, then `PING`, then `frame` again from
the start. Required analysis: which operations sit in cancellable branches; whether the
protocol can recover from a partial frame (it usually cannot without framing and resync); and
whether the connection must be torn down after any cancelled write. Correction: keep the
in-progress write outside `select!` (one writer task fed by a channel), or use a cancel-safe
primitive that tracks progress. Then test with a fake socket that accepts one byte per poll
while the competing branch fires.

## 9. Recovery implications

- After a deploy that fixes this, past duplicate charges are not repaired by the fix. The
  domain owner needs a reconciliation query over the idempotency or business key.
- Shutdown: a tracked in-flight task must be awaited during drain or recorded as pending for
  reconciliation. A process that exits mid-transaction leaves the outcome to the database.
  That is acceptable only if the transaction is atomic and the status endpoint reports it
  truthfully.

## 10. Sources and evidence limits

- Detach-on-drop, `&mut JoinHandle` cancel safety, `abort()` semantics, and the limits of
  `spawn_blocking`: [RS-ASY-E01] [RS-ASY-E02].
- `timeout` cancels by dropping, and polls before checking the deadline: [RS-ASY-E04] [RS-ASY-E05].
- `write_all`/`read_exact` are not cancel safe in `select!`: [RS-ASY-E11]. A cancelled
  `write_all` may leave a partial write and restarts from the buffer start: [RS-ASY-E13].
- Safe Rust prevents data races but not general race conditions: [RS-ASY-E10].
- `TaskTracker` spawn, `close` and `wait` semantics, and the `rt` feature that `spawn`
  needs: [RS-ASY-E16]. Read from `docs.rs/tokio-util/latest`; no resolved tokio-util
  version was recorded, so re-check against the project's locked version.
- Not established by any source here: driver rollback-on-drop behaviour, the exact
  idempotency SQL for a given database, and HTTP status semantics for a pending outcome.
  These are design judgments or project-specific unknowns.
