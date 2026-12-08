# Operational contracts and drain

## 1. Failure this addresses

The service starts with a wrong configuration and runs for hours before anyone notices. A
database blip makes every replica fail its liveness check at once, so the orchestrator
restarts the whole fleet and turns a brief dependency outage into a full one. A background
task panics and stops, but the process looks healthy. On deploy, `SIGTERM` makes the process
exit while an export is half written. None of this shows up in unit tests. All of it shows up
in production.

Decision supported: **what does this process promise at startup, while serving, and during
shutdown, and does the code keep those promises in a way an operator can observe?**

## 2. Applicability

- Long-running Rust services on Tokio. Tokio facts were verified against `docs.rs/tokio/latest`
  (1.54.1 at retrieval, floating). Confirm the version in `Cargo.lock`. Older releases are
  **unknown** until checked against their own docs.
- Probe *configuration* (paths, periods, thresholds, termination grace period) belongs to the
  kubernetes board or the relevant platform board. Telemetry pipelines belong to the
  opentelemetry and prometheus boards. This reference covers what the binary does.
- Local async mechanics (what a timeout cancels, queue bounds) belong to
  `rust-async-concurrency-agent`. This reference covers process-level contracts.

## 3. Invariant

| Contract | Must hold | Failure if not |
|---|---|---|
| Startup | Invalid or missing configuration stops the process with a clear error before it serves | Silent defaults; wrong behaviour discovered late |
| Liveness | Reports only whether *this process* can make progress | Restarts triggered by dependencies the restart cannot fix |
| Readiness | Reports whether this instance should receive new work, including "draining" | Traffic sent to an instance that is shutting down or not ready |
| Task visibility | Every long-lived task has an owner that observes its exit and panic | A dead worker inside a "healthy" process |
| Drain | Stop admitting, finish or hand off in-flight work within a stated bound, then exit | Half-written effects, or hangs until forced kill |

## 4. Decision procedure

1. **Startup.** Find where configuration is parsed. Missing or invalid values must fail fast
   with a non-zero exit, not fall back to a default nobody chose. Returning an error from `main`
   is the clean path. `std::process::exit` runs no destructors on any thread [RS-OPS-E07].
2. **Liveness.** List what the liveness handler touches. A dependency call there is a
   finding: the restart cannot repair the dependency, and every replica fails together
   (design judgment).
3. **Readiness.** Check that readiness includes dependency availability *and* a draining flag
   that flips at the start of shutdown.
4. **Task visibility.** For each `tokio::spawn` of a long-lived task, find who holds the
   `JoinHandle`. Dropping it detaches the task [RS-OPS-E01]. A panic in a task reaches program
   logic only as a `JoinError` with `is_panic()` to whoever awaits the handle [RS-OPS-E02],
   unless a custom panic hook records it. If no one awaits it, nothing acts on the panic: the
   default panic hook prints a message to stderr [RS-OPS-E11] while the process keeps reporting
   healthy. Stderr evidence of a panic is real triage evidence, not proof anything reacted.
5. **Panic strategy.** Read `[profile.release] panic`. With `"abort"`, a panic terminates the
   whole process. With `"unwind"` (the default for dev and release), it unwinds. Tests,
   benchmarks, build scripts, and proc macros ignore this setting [RS-OPS-E06]. So the test
   suite does not exercise release panic behaviour.
6. **Drain.** Trace the `SIGTERM` path end to end:
   - Async tasks still on the runtime when it shuts down run until their next yield point,
     then they are dropped [RS-OPS-E05]. They are not drained.
   - Started `spawn_blocking` work cannot be aborted [RS-OPS-E03]. Runtime shutdown waits for
     it indefinitely. `shutdown_timeout` stops waiting but does not cancel it [RS-OPS-E04].
   - A `JoinSet` is drained by `join_next` until empty. `abort_all` alone does not wait
     [RS-OPS-E09].
   - When `main` returns, the program ends even if other threads are running, and their
     destructors may not run [RS-OPS-E08]. But `#[tokio::main]` builds the runtime inside
     `main` and calls `block_on` [RS-OPS-E10], so the runtime is dropped, and its `Drop` waits
     for started blocking work [RS-OPS-E05], before `main` actually returns.
7. **State the bound.** The drain bound must fit inside the platform's termination grace
   period. Get that value from the deployment owner; do not assume it.

## 5. Defective case

```rust
#[tokio::main]
async fn main() {
    let cfg = Config::from_env();                      // unset vars → defaults, no error
    let app = App::connect(&cfg).await.unwrap();

    tokio::spawn(reconcile_loop(app.clone()));         // JoinHandle dropped
    let server = serve(app.clone(), cfg.addr);         // routes: /livez, /readyz, /export

    let mut term = signal(SignalKind::terminate()).unwrap();
    tokio::select! {
        _ = server => {}
        _ = term.recv() => std::process::exit(0),
    }
}

async fn livez(app: App) -> Health {
    if app.db.ping().await.is_ok() { Health::Ok } else { Health::Fail }
}

async fn export(app: App, batch: Batch) -> Result<(), Error> {
    let id = batch.id;                                 // `batch` moves into the closure
    tokio::task::spawn_blocking(move || write_export_file(&batch)).await??;  // ~40 s
    app.db.mark_exported(id).await
}
```

Analysis:

1. **Startup:** `from_env` falls back to defaults. A typo in a variable name ships a service
   pointed at the wrong endpoint, and it starts "healthy".
2. **Liveness cascade:** `/livez` pings the database. A database failover fails liveness on
   every replica together, and the restarts add load to a recovering database (design judgment).
3. **Invisible task death:** the reconcile handle is dropped, so the task is detached
   [RS-OPS-E01]. If it panics, the `JoinError` that would report it is never read
   [RS-OPS-E02]. Under `panic = "abort"` the same panic would kill the process instead
   [RS-OPS-E06]. Either way the behaviour was never chosen.
4. **Drain:** `exit(0)` runs no destructors [RS-OPS-E07]. An in-flight export file is cut off
   mid-write, and `mark_exported` never runs. Replacing `exit` with "return from `main`" is
   not enough on its own: the runtime then drops async tasks at their next yield
   [RS-OPS-E05], and waits without limit for the started blocking export to return
   [RS-OPS-E04], because `#[tokio::main]` drops the runtime inside `main` [RS-OPS-E10]. Exit
   is delayed by up to the export's remaining ~40 s, and the pod is force-killed if that
   exceeds the platform grace period.

## 6. Corrected approach

The naive fixes fail. Removing the liveness probe hides deadlocks. Wrapping everything in
`catch_unwind` hides bugs and does nothing under `panic = "abort"`. A fixed `sleep` before exit
neither bounds nor confirms drain. Instead:

- **Startup:** parse into a validated type, `Config::try_from_env()?`. Return the error from
  `main` so the process exits non-zero before serving.
- **Liveness** checks only in-process progress, for example a heartbeat the main loops update.
  **Readiness** checks dependencies and a `draining` flag.
- **Supervised tasks:** keep background tasks in a `JoinSet` that `main` awaits alongside the
  server. On a `JoinError` with `is_panic()` [RS-OPS-E02], log it, flip readiness, and exit
  non-zero, so the orchestrator restarts a process that is actually broken.
- **Drain order** on `SIGTERM`: set `draining` (readiness fails) → stop accepting → wait for
  in-flight requests up to a bound → close work queues → drain the `JoinSet` with `join_next`
  [RS-OPS-E09] → wait for blocking exports up to a bound, and record any still running as
  pending for reconciliation, because they cannot be aborted [RS-OPS-E03] → shut the runtime
  down with a bound → return from `main`.
- **Bounded runtime shutdown:** returning from an `#[tokio::main]` body is not bounded, because
  the macro's runtime is dropped inside `main` [RS-OPS-E10] and `Drop` waits forever for
  started blocking work [RS-OPS-E05]. Build the runtime explicitly and, after `block_on`
  returns, call `shutdown_timeout(bound)` (or `shutdown_background()`). Blocking work still
  running at the bound is leaked, not cancelled, and the calling thread is unblocked
  [RS-OPS-E12] [RS-OPS-E04]. Those exports were already recorded as pending, so leaking them
  loses no record of them:

```rust
fn main() -> Result<(), Error> {
    let cfg = Config::try_from_env()?;                // fail fast, non-zero exit
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;                                    // io::Error converts into Error
    let outcome = rt.block_on(serve_until_drained(cfg)); // steps above; records pending exports
    rt.shutdown_timeout(std::time::Duration::from_secs(5)); // bound < grace period
    outcome
}
```

- **Exports** write to a temporary name and rename on completion (design judgment), so a cut-off
  write leaves no partial file that looks finished. The effect boundary is owned with
  `rust-async-concurrency-agent` and `rust-domain-api-correctness-agent`.

## 7. Validation steps and expected behaviour

Nothing was run by this skill. The change owner runs these against the release artifact.

| Property | Test / command | Expected |
|---|---|---|
| Fail fast | Start with a required variable unset | Non-zero exit and a named error before the listener binds |
| Liveness isolation | Block the database, poll `/livez` and `/readyz` | Liveness stays OK; readiness fails |
| Task panic visible | Inject a panic into the reconcile loop | Error logged, readiness fails, non-zero exit |
| Bounded drain | Send `SIGTERM` during a slow export | Readiness fails first; exit within the stated bound, including runtime shutdown (`shutdown_timeout`, not `#[tokio::main]` drop) [RS-OPS-E12]; unfinished export reported as pending |
| Release panic strategy | Same panic test on a release-profile build | Matches the documented strategy; tests alone do not show it [RS-OPS-E06] |

## 8. Valid and ambiguous cases

- **Valid:** a liveness handler that returns OK unconditionally, for a process whose only
  failure mode is crashing. It is crude but cannot cascade. Note it as low value, not as a defect.
- **Valid:** `panic = "abort"` chosen deliberately, so any panic restarts the process, with
  restarts and exit codes alerting. The behaviour is chosen and observable.
- **Ambiguous:** a readiness check that pings a cache whose loss degrades but does not break the
  service. Whether to fail readiness depends on the degraded-mode contract. Ask the service owner.

## 9. Recovery implications

Work cut off by a forced kill must be found and finished or reversed after restart. That needs
a durable record of in-flight work (for example, exports marked started but not finished), not
in-memory state. Without it, recovery is manual and the gap is **unknown**.

## 10. Sources and evidence limits

- Detach on drop and panic surfacing via `JoinError`: [RS-OPS-E01] [RS-OPS-E02].
- Blocking work cannot be aborted, shutdown waits for it, and async tasks are dropped at
  yield: [RS-OPS-E03] [RS-OPS-E04] [RS-OPS-E05]. `JoinSet` drain: [RS-OPS-E09].
- Panic strategy and its test-time exemption: [RS-OPS-E06]. `exit` skips destructors:
  [RS-OPS-E07]. `main` return ends the program: [RS-OPS-E08].
- `#[tokio::main]` expansion: [RS-OPS-E10]. Default panic hook prints to stderr: [RS-OPS-E11].
  Bounded runtime shutdown leaks unfinished work: [RS-OPS-E12].
- Not established by any source here: orchestrator probe semantics, grace-period defaults,
  restart back-off, or filesystem rename atomicity on a given platform.
