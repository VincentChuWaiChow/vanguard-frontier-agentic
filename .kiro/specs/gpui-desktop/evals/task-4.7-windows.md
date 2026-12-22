# Task 4.7 on Windows: worker cancellation and shutdown decisions (2026-12-20)

This record follows the owner ruling of 2026-12-20 (Windows-first Desktop
development) in `tasks.md`. It covers only the Windows-applicable
prerequisites of task 4.7. Task 4.7 stays unchecked. Its acceptance criteria,
dependencies and listed paths are unchanged. Native macOS verification is
DEFERRED / UNVERIFIED. WSL is never native Linux acceptance.

## Spec

Task 4.7 Positive: actual scans cooperate with cancellation; controlled
SQLite busy or interruption, writer drain and foreground shutdown
acknowledgment finish with observed worker exit and preserved evidence.

Task 4.7 Negative: dropping a future, returning from `shutdown_timeout` or
passing subprocess-only admission cannot prove blocking workers stopped; no
premature terminal or shutdown success under pressure.

Design D3: blocking scans check cooperative cancellation between files and
workspaces. SQLite work uses its owning worker with a bounded busy wait and
explicit interruption where supported. Writer drain finishes before the
service runtime is joined off the UI thread, and the window exits only after a
shutdown acknowledgment.

Dependencies:

- 2.6 has its Windows prerequisites implemented: engine operations, the
  Desktop bridge and native admission. See `task-2.6-windows.md`.
- 3.4 and 4.3 have their installation-free preparation done:
  `task-3.4.md` and `task-4.3.md`.
- What those tasks still lack is native and full completion, and 4.3's real
  helper wiring through 4.4, which stays unchecked. That is missing
  verification or a later task. It is not missing implementation that 4.7
  needs here.

## Decisions

- D-1 Scans cooperate through a caller-supplied cancellation check. A new
  `ReportService::generate_cancellable` checks it between the catalog load,
  the scan and each report-type section, and between workspaces where the scan
  iterates them. A cancel returns a distinct cancelled result, never a partial
  report presented as complete. The existing `generate` delegates with a check
  that never cancels, so the TUI and the governance snapshot keep their
  behavior.
  - This touches `tools/vfa-engine/src/headless/reporter.rs`. That file is
    not in 4.7's listed paths, but it is in 3.4's.
  - 4.7's Positive ("actual scans cooperate with cancellation") and design D3
    require it. The listed paths in `tasks.md` stay as written; this record
    states the extension.
- D-2 The host's check is the request cell's own phase: cancelled while
  running. There is no second cancellation state.
- D-3 A cancelled running scan publishes a new
  `ReportCompletion::CancelledWhileRunning`, but only after the blocking
  worker's `JoinHandle` completes. The worker's exit is observed, never
  assumed. If the scan finished before it saw the cancel, the actual report
  wins, as `Report { cancellation_requested: true }`. The contract comment
  that started report work cannot be interrupted is updated.
- D-4 The journal writer is drained at shutdown, never interrupted.
  - Primary source (sqlite.org, `sqlite3_interrupt`): an interrupted
    INSERT, UPDATE or DELETE inside an explicit transaction rolls the whole
    transaction back. Interrupting an append would turn committable evidence
    into a failure, against R10.9 and 4.7's "preserved evidence".
  - A busy writer is bounded by the existing 250 ms busy timeout.
  - The documentation retrieved does not say whether `sqlite3_interrupt` cuts
    short a busy-handler wait, so this record claims neither.
  - Scans open no SQLite connection (`ReportService` never opens the index),
    so no scan query needs interrupting.
  - D3's "explicit interruption where supported" therefore has no applicable
    site now. Explicit interruption is not used.
- D-5 The engine host may own the evidence controller, which owns the journal
  and its profile lock. A new start variant hands the host an
  `EvidenceController`. A Wait or Cancel shutdown runs in this order:
  1. Stop admission.
  2. Cancel or drain the active work and observe its worker's exit.
  3. Close the controller with its explicit `close`, which drains admitted
     appends, joins the writer and releases the profile lock.
  4. Drop the runtime.
  5. Acknowledge.

  A close error is the shutdown result, never success. It is never discarded
  by `Drop`. Hosts started without a controller behave as today.
- D-6 Hosts started without a controller keep today's behavior: no profile or
  journal is opened. Browsing never needs the journal.
- D-7 The catalog watcher stays out of this worker set. Task 3.2 owns its
  lifecycle, and it is not host work.
- D-8 No authorization, helper launch or new evidence semantics. Probe
  admission stays task 4.3's inert-probe controller.
- D-9 Tests are deterministic. Ordering comes from cancellation checks that
  count calls, from the existing gated-probe precedent in `runtime.rs` and
  from real temporary profiles, never from sleeps.

## Increments

1. Engine: `reporter.rs` (D-1), `runtime.rs` and `contracts.rs` (D-2, D-3,
   D-5), and `tests/worker_shutdown.rs`. The tests must show:
   - the scan stops at the next check after a cancel;
   - the cancelled outcome appears only after the worker exits;
   - an uncancelled scan gives the full report;
   - after the acknowledgment, the profile lock can be reacquired at once and
     admitted evidence is present on reopen;
   - a close error is the shutdown result;
   - a Cancel shutdown with saturated retention never acknowledges before
     the worker exits.
2. Desktop headless (`tests/bridge.rs`): a foreground cancel of a real scan
   delivers the cancelled-while-running outcome, then the acknowledgment.
3. Native (`tests/native_smoke.rs`): `--scenario worker_shutdown --backend
   windows`, in a real window with a temporary profile. Other backends fail
   closed.

## Evidence

Each increment records its RED run, GREEN run and the mutations that tests
kill in the sections below.

### Increment 1: engine (2026-12-20)

- Not committed. The first independent review rejected it for test gaps,
  not code defects:
  - The production report worker's cancellation wiring was duplicated by
    the test probe, so a worker that never cancels passed every test.
  - A close error discarded at the host's call site was not caught.
  - The cancellation checks were counted, not placed.
  - D-6 had no direct test.

  A fix and a second review are running.
- Deviation from D-5's step order: after a host panic, the controller closes
  before the runtime drop, so a blocking worker may still be running. That
  is before its exit is observed. It is safe because no work holds the
  controller (D-8). The record states it here rather than leave it in a
  delegate's report.

## Owner ruling, PR #271 (2026-12-20)

- Decision 1: the PR stays a draft on this branch. Normal commits and pushes
  are authorized; no merge, publication, release or additional PR.
- Decision 3: the path extension is approved. `reporter.rs` and
  `contracts.rs` are added to 4.7's Paths in `tasks.md`; requirements,
  dependencies and acceptance criteria are unchanged. Scan cancellation reuses
  the current report generation. There is no second scanner and no second
  cancellation state.
- Decision 4: a minimal `#[cfg(test)]` journal-close fault seam is accepted.
  It may not use a production switch, an environment-variable backdoor, a new
  dependency or a trait hierarchy. It must run the real shutdown
  orchestration, inject only the close failure and be absent from non-test
  builds. A test must fail when the close error is discarded.
- Additional requirement: resolve or prove safe the panic-path ordering
  deviation above, and prove by mutation that the four rejected test gaps
  are closed.
- Decision 2, the supervisor-panic rule, belongs to task 2.6. See
  `task-2.6-windows.md`.

### Increment 1 result (Windows 11 host)

- Built:
  - `ReportService::generate_cancellable` reuses the existing generation.
    `generate` is the same code with a check that never cancels, and its
    output is unchanged.
  - Checks run after the catalog load, before the scan, before each
    workspace and before each report-type section.
  - One shared `report_worker` serves production and the gated test probe.
  - `ReportCompletion::CancelledWhileRunning` is published only after the
    worker's `JoinHandle` completes.
  - `EngineHost::start_with_evidence` closes the controller explicitly at
    shutdown. A close error is `EngineError::EvidenceClose` and is never
    success. `start()` opens no journal.
- RED: `tests/worker_shutdown.rs` failed to compile (6 errors: the new type,
  method, variant and start function did not exist).
- GREEN, from `tools/vfa-tui`, rerun by the orchestrator:
  - fmt, clippy and the non-test build and clippy are clean.
  - `cargo test --no-fail-fast`: 1536 passed, 0 failed.
  - `worker_shutdown` passes 6 of 6 on the 1.97 MSRV.
  - Desktop clippy and the headless tests pass on 1.99.1.
- The second review accepted the increment. These mutants are killed:
  - a production check that never cancels;
  - a close error discarded at the call site;
  - close by Drop (dead-code errors at compile, and by a test once allowed);
  - a catalog check moved before the load;
  - a workspace check moved after that workspace's scan;
  - `start()` opening a journal;
  - a section check removed, or turned into `break`;
  - the cancelled outcome published from `cancel()`;
  - the acknowledgment sent before the close;
  - `shutdown_background` or `shutdown_timeout(0)`;
  - the shared worker skipping `begin()`;
  - the test seam compiled into non-test builds (compile errors).
- Known survivors, to address next:
  - Only the real controller arm closing by Drop: Drop and `close` both run
    `finish()`, and only the error differs.
  - A lost `begin()` CAS ignored on the report arm. The process arm has this
    test; the report arm did not, before this change either.
  - The close order against the runtime drop, which is the panic-path
    deviation.
- Timing: two kills depend on 200 ms negative windows, though their passing
  paths are deterministic. A failing evidence close also kills the
  early-acknowledgment mutant without any timing.
- Unrelated flake: `a_burst_of_catalog_writes_is_a_bounded_number_of_reloads`
  (`tests/catalog_session.rs`, catalog watcher) failed in 2 of 15 mutant runs
  under load and passed in clean runs. This diff does not touch the watcher.
  Correction (2026-12-22): explained by the test's bound, not a random
  flake. The bound of 5 was a wall-clock assumption, and the test was
  replaced in `0d986e9c`; see evals/task-6.3-windows.md, "Windows follow-ups
  (2026-12-22)".
- Follow-up (same day): `report_work_cancelled_before_begin_never_scans`
  closes the report-arm `begin()` survivor. It fails when the mutant ignores
  a lost `begin()` CAS. The workspace tests pass 1537 with 0 failures, and
  fmt and clippy are clean.
- Follow-up (same day): the panic-path deviation is resolved, not argued
  safe. The host thread now drops the runtime, which waits for started
  blocking work, before it closes the controller. The close therefore
  follows every worker's observed exit on every path, and the
  acknowledgment follows the close. The new test
  `host_panic_closes_evidence_only_after_blocking_work_exits` uses a real
  controller on a private profile. Held blocking work, left running by a
  host panic, tries to reacquire the profile. That must fail, because the
  profile is still owned. After the acknowledgment, the profile reacquires.
  The old order (close, then drop) failed the test 3 times out of 3 with
  "the controller closed before the blocking work exited". The workspace
  tests pass 1538 with 0 failures. fmt, clippy and the non-test build are
  clean.
- Follow-up (same day), owner decision 4: the host now holds the real
  `EvidenceController` directly. The `HostEvidence` enum and its test double
  are gone. `OperationJournal` gains a test-only fault in
  `persistence/operations.rs`, `close_fault::with_failing_close`. It marks a
  journal at `open` on the opening thread. That journal's writer still
  closes its real SQLite connection and releases the profile, then reports
  a fixed I/O error as its close result. There is no configuration switch,
  no environment variable, no new dependency and no trait. The test
  `a_failing_evidence_close_is_the_host_shutdown_result` runs the real
  shutdown with such a controller. It expects that error as both the
  acknowledgment and the join result, then reacquires the profile.
  Mutation results:
  - Closing by Drop (the earlier surviving mutant): the test fails.
  - Discarding the close error in `closed_result`: the test fails.
- Non-test builds exclude the seam: the fault's error text occurs 0 times
  in the non-test `vfa_engine` rlib and 2 times in the test binary, the
  positive control. The workspace tests pass 1538 with 0 failures. fmt,
  clippy and the Desktop `cargo check` are clean.

### Increment 2: Desktop bridge (2026-12-20)

- No bridge code changed. The bridge already passes `cancel`, `phase` and
  the retained outcome straight through.
- Test `foreground_cancel_of_a_running_scan_delivers_then_acknowledges` in
  `tools/vfa-desktop/tests/bridge.rs` runs 25 attempts. Each one does this
  through the bridge on GPUI's test executor:
  - starts a real `All` report;
  - waits until the engine reports it has left the queue, then cancels;
  - waits for foreground delivery;
  - checks that the delivered outcome is the engine's retained `Arc`;
  - accepts only the (answer, outcome) pairs the engine allows;
  - releases the request.
  At least one attempt must deliver `CancelledWhileRunning`. After the
  attempts, a Wait shutdown must acknowledge success, then the host joins.
- Limit, stated plainly: the public API cannot hold a scan running, so this
  test does not force the cancelled-while-running branch. The engine's
  inline gated probe forces it (increment 1). Here it was observed in 25 of
  25 attempts in each of 5 runs.
- Mutation:
  - A bridge `cancel` that never reaches the engine: the test fails on the
    disallowed pair.
  - A scan that ignores cancellation: the test fails, with no
    cancelled-while-running delivery.
- Desktop gates: fmt and clippy are clean, including the `native_smoke`
  target. All Desktop tests pass, with bridge at 8.
- GPUI's test executor is not native-renderer proof. The native scenario is
  increment 3.

### Increment 3: native Windows worker shutdown (2026-12-20)

- `native_smoke --scenario worker_shutdown --backend windows`, in
  `tools/vfa-desktop/tests/native_smoke.rs`. Every other backend fails
  closed with "not implemented on the `<backend>` target"; this was checked
  for `x11` and `macos`.
- Before the window opens, the child creates a temporary profile and runs
  recovery. It commits one probe's start and terminal evidence through a
  real `EvidenceController`, then hands the controller to a persistent host
  through `start_with_evidence`. `own_host` gained a `start` parameter
  (`own_host_from`) for this; there is no other new helper.
- In one real bootstrap window, through `EngineBridge`:
  - a real `All` scan is cancelled from the foreground once it has left
    the queue;
  - the profile lock is tried before a Wait shutdown;
  - after the acknowledgment, the profile is reacquired and the journal is
    reopened to compare both committed receipts;
  - the host joins off the UI thread.
- The parent judges from the child's record, using the same
  `failed_checks` path as admission. The key `admission_failed_checks` is
  now `failed_checks` for both scenarios. The scan step requires
  `CancelledWhileRunning` with `RequestedForStartedWork`, running at the
  cancel and terminal after delivery. The shutdown step requires a busy
  profile before, an `Ok` acknowledgment, a released profile at the
  acknowledgment and preserved evidence. It also requires the time order,
  the parent's wall clock covering the child, and a reported GPU.
- GREEN: 3 of 3 runs PASS on the RTX 5080, each between 0.6 and 0.8 s.
  Native admission still PASSes after the parent change. Evidence was
  written to `%TEMP%\vfa-win-worker-<stamp>` and not committed.
- Mutation:
  - A scan that ignores cancellation: FAIL, on the scan-cancel completion.
  - A host that keeps its controller until thread exit, which acknowledges
    before the close: the native scenario still PASSes (2 of 2). The host
    thread drops the controller, releasing the profile, before the
    foreground's reacquire. The engine integration test
    `shutdown_ack_follows_writer_drain_and_owner_release` passes for the
    same reason. Four engine unit tests fail on it, including
    `a_failing_evidence_close_is_the_host_shutdown_result` and
    `shutdown_ack_follows_the_evidence_close`. So this order is guarded in
    the engine, not natively. The README states this.
- Desktop gates: fmt, check, and clippy on all targets and on
  `native_smoke` are clean. All Desktop tests pass.
- Limits: the evidence is self-reported by the child. The public API cannot
  hold a scan running, so a scan that finishes first fails the run instead
  of passing. This is not pixel, AT or IME proof, nor full application
  shutdown. Native macOS and Linux remain DEFERRED/UNVERIFIED.

## Handoff (2026-12-20, host shutdown)

Owner decisions 2 and 4 and the panic-path close order are now done. Each
was reviewed, tested and committed; decision 2 is recorded in
`task-2.6-windows.md`. The local stash from the stopped implementer is
superseded and is not evidence.

The three Windows-applicable 4.7 increments are implemented and evidenced.
Task 4.7 stays unchecked, because its macOS and Linux native parts remain
DEFERRED/UNVERIFIED. The scoped preparation of 6.1 is in
`task-6.1-windows.md`. It is blocked on owner inputs before any UI edit,
and 6.2 and 6.3 wait on 6.1.

