# Reproducible scheduling, loom, and shrinking a failure

## 1. Failure this addresses

A concurrency test is green on the author's laptop and red once a week in CI, or green for the
whole life of a defect because the racing interleaving almost never occurs. Maintainers rerun
the red job until it passes, or add `sleep` calls until the flake "goes away". The misleading
success signals: `thread::sleep(10ms)` as synchronization, a test that passes 100 times in a
row, and a failure report with no seed, no schedule and a 400-step input nobody can read. This
guide is the test edit: make scheduling an input the test controls, enumerate interleavings
where the primitive is small enough, record a seed for everything else, and reduce a failing
input to a minimal reproduction. Tests only; no production edits.

## 2. Applicability

- Rust 1.100.1. tokio 1.54.2 with the `test-util` feature for fake time. loom 0.7.3 as a
  dev-dependency for exhaustive interleavings. Check the locked versions.
- Trigger: a test that uses `sleep`, a wall clock, `yield_now`, thread timing, or random input
  without a recorded seed; a lock-free or hand-rolled synchronization primitive; a flaky test.
- Exclusion: single-threaded logic (use the state-machine guide); anything loom cannot see
  (code not built on loom types, or dependent on `Relaxed` reorderings) [RS-TIMP-E03].

## 3. Invariant

Every test outcome is a function of explicit inputs: a seed, a scripted event order, or an
exhaustively explored schedule. Rerunning with the same inputs gives the same verdict. Observable
failure: the same test passes and fails on identical code and inputs, or a failure message does
not contain what is needed to replay it. Owner: the test module.

## 4. Decision procedure

1. Classify each source of nondeterminism in the test: wall time, thread scheduling, random
   input, `select!` branch order, test-harness parallelism. Fix the one that is not an
   explicit input.
2. Time: if the code under test uses tokio timers, use `#[tokio::test(start_paused = true)]` or
   `tokio::time::pause()`; with no other work the clock auto-advances to the next timer, so
   `sleep(1h)` costs no wall time [RS-TIMP-E06]. If it uses `std::time::Instant`, tokio's pause
   does not apply [RS-TIMP-E06]; the production code needs an injectable clock. That is a
   production change: report the seam you need and stop.
3. Ordering between threads: replace `sleep` with an explicit gate: `Barrier` to start
   contenders together [RS-TIMP-E07], a channel the test controls to release one step, and
   `recv_timeout` to bound a wait [RS-TIMP-E14].
4. `select!` branch order: by default it is random, `biased;` is top-to-bottom
   [RS-TIMP-E10]. A test must not depend on which ready branch wins unless production uses
   `biased;`; if it matters, assert the invariant for either order.
5. Small shared-state primitive (a counter, a handoff slot, a tiny queue) built on atomics or
   locks: write a loom test [RS-TIMP-E01]. If the primitive cannot be swapped to loom types,
   say loom cannot see it [RS-TIMP-E03].
6. Randomized input: own the generator (seed printed on failure). Decide a shrinking
   strategy (section 6) before the first run.
7. Harness parallelism: tests share process-wide state only if the code does. Run the focused
   test with `-- --test-threads=1` to separate a harness-ordering effect from a code race
   [RS-TIMP-E08].

## 5. Defective case

```rust
#[test]
fn shutdown_drains() {
    let (q, done) = start_worker();
    for i in 0..10 { q.submit(i); }
    q.shutdown();
    std::thread::sleep(Duration::from_millis(50));   // "enough time"
    assert_eq!(done.count(), 10);
}
```

Mechanism: the 50 ms is a guess about scheduler speed. On a loaded CI host the worker finishes
late and the test fails; on a fast host it passes even if `shutdown` returns before the drain
completes, because the worker happens to win. The test cannot distinguish "drained before
shutdown returned" from "drained eventually", which is the property under test.

## 6. Corrected approach

Replace time with an event the test waits on, bound the wait, and hold the worker so the
order the test depends on cannot happen by luck.

```rust
#[test]
fn shutdown_returns_only_after_drain() {
    let gate = Gate::closed();                         // test seam: worker parks before each job
    let (q, done) = start_worker(gate.clone());
    for i in 0..10 { q.submit(i); }
    let (tx, rx) = std::sync::mpsc::channel();
    let h = std::thread::spawn(move || { q.shutdown(); tx.send(done.count()).unwrap(); });
    // While the gate is closed no job can finish, so a shutdown that returns now has not drained.
    if let Ok(n) = rx.recv_timeout(Duration::from_millis(200)) {
        panic!("shutdown returned with {n} of 10 jobs done while work was held");
    }
    gate.open();
    let at_return = rx.recv_timeout(Duration::from_secs(5)).expect("shutdown hung after release"); // [RS-TIMP-E14]
    assert_eq!(at_return, 10, "shutdown returned before drain");
    h.join().expect("shutdown thread panicked");       // Err if it panicked [RS-TIMP-E09]
}
```

The count is read inside the shutdown thread at the moment `shutdown` returns, not later by
the test, so a worker that drains afterwards cannot hide an early return. A `shutdown` that
returns without joining is caught on every run: it returns while the gate is closed, with no job
done. The 200 ms window only limits a slower defect, one that returns early but after the window;
the second assertion still catches it unless the worker finishes in between, so report that
remaining gap. The 5 s bound turns a hang into a failure instead of a stuck test [RS-TIMP-E14].

Loom for a small primitive (a slot handed from producer to consumer):

```rust
#[cfg(loom)]
#[test]
fn handoff_never_loses_value() {
    loom::model(|| {                                       // closure re-run per schedule [RS-TIMP-E01]
        let slot = loom::sync::Arc::new(Slot::new());      // Slot built on loom::sync types
        let s2 = slot.clone();
        let t = loom::thread::spawn(move || s2.put(7));
        let got = slot.take_blocking();                    // spin loops call loom::thread::yield_now [RS-TIMP-E05]
        t.join().unwrap();
        assert_eq!(got, 7);
    });
}
```

Run: `RUSTFLAGS="--cfg loom" cargo test --test loom_slot --release` [RS-TIMP-E02]. For bigger
models set `LOOM_MAX_PREEMPTIONS=3`, which bounds the search and so is no longer exhaustive
[RS-TIMP-E03]. These commands start with an environment variable, which the writer's host
policy does not allow, and `--config` is denied too: the writer adds the loom test behind
`cfg(loom)`, confirms the ordinary `cargo test` still passes, and hands the loom command to
the owner as a check marked NOT RUN.

Shrinking by hand when you generate operation sequences (design judgment, not a documented
API): on failure, repeat until no change helps. (a) Try deleting the second half, then
quarters, then single operations; keep a deletion only if `run(seed, ops)` still fails with the
same kind of mismatch. (b) Try replacing each payload value with `0`. (c) Print the remaining
`Vec<Op>` with `{:?}` and paste it as a fixed `#[test]` named for the defect. Edit steps for the
whole guide: swap sleeps for gates or fake time, add `loom` only behind `cfg(loom)` in
`[target.'cfg(loom)'.dev-dependencies]` or `[dev-dependencies]`, print the seed in every
`assert!` message, and keep the minimal reproduction as a regression test.

## 7. Validation steps and expected behaviour

1. On correct code, `cargo test` passes; run the focused test 200 times in a loop inside the
   test body (a `for _ in 0..200`), and under `-- --test-threads=1`, and expect no failure.
2. Run against a seeded defect through a switch the project provides (a defect feature or
   `cfg`), never by editing production `src/**` or copying it into a scratch crate: a
   `shutdown` that returns before joining the worker. The gate-based test must fail on every
   run, not intermittently; if it fails only sometimes it is still racing a clock. For loom,
   the owner's run with a `Release`/`Acquire` pairing or the wait removed must report a failing
   execution deterministically [RS-TIMP-E01]. With no switch, list the defect for the owner as
   a check marked NOT RUN.
3. Replay a failing loom run by saving its path with `LOOM_CHECKPOINT_FILE=run.json`
   (`--features checkpoint`) and tracing with `LOOM_LOG=trace` [RS-TIMP-E04]; like the loom run
   itself, this is the owner's command. Replay a seeded test by adding a fixed test that calls
   it with the failing seed, not with a `SEED=<n>` prefix.
4. Confirm the shrunk reproduction is shorter than the original input and still fails; then
   rerun without the defect switch and confirm green (`git diff` shows only test changes).
5. `cargo clippy --all-targets`, `cargo fmt --check`.

Reading failures: a loom failure names a schedule, so the bug is real unless the model
mis-mocks a dependency. A gate test that hangs means the production code never signals; the
timeout message must say which gate. Limits: loom is exhaustive only up to the preemption bound
and cannot reach every `Relaxed` reordering [RS-TIMP-E03]; fake time proves logic, not real
timer drift.

## 8. Valid and ambiguous cases

- Valid: `tokio::time::sleep` under `start_paused`, because the sleep consumes virtual time
  and the clock advances only when the runtime is idle [RS-TIMP-E06].
- Valid: a short bounded `recv_timeout` used as a failure detector, not as synchronization.
- Ambiguous: a test that mixes paused tokio time with blocking I/O. Auto-advance can race
  ahead while a blocking call is outstanding; the docs describe wrapping that I/O in
  `spawn_blocking` to prevent auto-advance [RS-TIMP-E06]. The resolving fact is whether the
  I/O is the thing being timed.

## 9. Recovery implications

A flaky test already in CI: do not add retries; convert it using the steps above, or mark it
`#[ignore]` with a reason only as an interim, and say so in the report. If a loom model cannot
express the real code (it uses std types), keep the test narrow and state what is not
covered. Reproductions are additive tests and revert cleanly. If a shrunk case reveals a
production defect, report it with the seed; the fix is a separate, production-owner change.

## 10. Sources and evidence limits

- loom model, types, limitations, replay, yielding: [RS-TIMP-E01] [RS-TIMP-E02] [RS-TIMP-E03]
  [RS-TIMP-E04] [RS-TIMP-E05]. Fake time: [RS-TIMP-E06]. Gates and bounded waits:
  [RS-TIMP-E07] [RS-TIMP-E14]. Harness threads: [RS-TIMP-E08]. Join propagating panics:
  [RS-TIMP-E09]. `select!` order: [RS-TIMP-E10].
- Shrinking and seed recording are design judgment; third-party crates (proptest and similar)
  are not documented in the ledger, so confirm their persistence and shrink behaviour from
  the locked version's documentation.
- Open: not verified here whether the locked loom version needs the `checkpoint` feature
  flag name shown; read its `Cargo.toml` features first.
