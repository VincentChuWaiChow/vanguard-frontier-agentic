# Task 2.6 on Windows: lifecycle contract and decisions (2026-12-20)

Scope: the Windows-applicable prerequisites of task 2.6 under the owner ruling
of 2026-12-20 recorded in `tasks.md`. Task 2.6 stays unchecked. Native macOS is
DEFERRED / UNVERIFIED, and WSL is not native Linux. This file is the acceptance
oracle for the increments below; it changes no criterion in `tasks.md`.

## Spec

From `tasks.md` (2.6), `requirements.md` R9.1-R9.9 and R14.4, and design D3,
D7, D10 and D11:

- One terminal outcome per operation, serializing exit, cancel and timeout
  (R9.2).
- Cancellation before launch spawns nothing.
- Cancellation or timeout terminates and reaps the child tree (R9.3). On
  Windows that is the kill-on-close Job Object (D7).
- Duplicate or late events, and cleanup uncertainty, never pass admission.
- Cancel-to-terminal within 10 s (R14.4).
- A Wait or Cancel shutdown reaps and drains before the runtime stops (R9.7),
  and the engine keeps the async runtime context throughout (R9.9).

## Decisions

- D-1 One phase machine. Operations reuse the host's existing `RequestCell`
  phase machine and registry in `engine/runtime.rs`; there is no second cell.
  The cell gains one wake-up (`tokio::sync::Notify`), signalled when a cancel
  moves running work to cancelling. A running operation waits on it and then
  calls `request_root_stop`.
- D-2 Outcome type. `ReportCompletion` gains a `Process` variant. The variant
  carries a `ProcessTerminal`, copied process facts and
  `cancellation_requested`. The type keeps its name, because renaming it would
  touch every consumer for no behaviour.
- D-3 Terminal mapping, which is pure and lives in `engine/operations.rs`:
  - `Exited { code }`: the root exited on its own (no stop reason), even when a
    cancel arrived late. A late cancel only sets `cancellation_requested`
    (observed exit wins, D10).
  - `Stopped { reason }`: the engine stopped the root for `Requested`,
    `Timeout`, `Protocol` or `Io`, and the descendant cleanup was verified.
  - `CleanupUnverified { reason }`: the stop was not followed by a verified
    descendant cleanup, or a job stop or job drain failed (also after a natural
    exit). This is never success, never `Stopped`, and never passes admission.
  - `LaunchFailed`: the process could not be started. This does not fail the
    host.
  - A cancel before launch keeps the existing `CancelledBeforeStart`.
- D-4 Unix before 2.2. `descendant_cleanup_verified` is always false on Unix,
  so every Unix stop maps to `CleanupUnverified` until 2.2 lands. Shared tests
  assert that per-OS value under `cfg`; they are never gated away.
- D-5 Operation identity. The 2.6 operation ID is the host `RequestId`.
  `EngineClient::phase` exposes `Queued`, `Running`, `Cancelling` or `Terminal`
  for R9.1. Binding the journal operation ID and the session source context is
  left to 4.3 and 5.x.
- D-6 Output. Operations launch through `spawn_bounded_redacted`, the safe
  display projection. The two record receivers reach the caller through a
  one-shot after launch. A cancel before launch drops the one-shot, so nothing
  is ever delivered.
- D-7 Shutdown. The host loop already tracks one active task and returns only
  when no active task remains. Running process work awaits the bounded
  handle's `wait()` after any stop, so runtime drop and `ShutdownTicket` follow
  an observed reap and drain. No `shutdown_timeout`, no sleep.
- D-8 One active request at a time stays (no new concurrency).
- D-9 No authorization, preview binding or trust check is added. Those belong
  to 4.5 and 5.3; callers pass an already validated `ProgramSpec`.
- D-10 The "Windows timeout with a complete export protocol" decision stays
  with 2.4. The create-then-assign crash window stays open
  (create-in-job is nightly-only).
- D-11 A real job-stop or job-drain failure cannot be provoked without
  privileges. Its handling is proven by the pure mapping tests and the existing
  `job_cleanup_verdict` unit tests, not by a native run.

## Increments

1. Engine (`operations.rs`, `runtime.rs`, `contracts.rs`,
   `tests/lifecycle.rs`): the mapping, process work in the host, the phase
   query, prelaunch cancel, a single outcome, an idempotent late cancel,
   timeout, and Cancel and Wait shutdown with an observed reap.
2. Desktop headless (`engine_bridge.rs`, `tests/bridge.rs`): process outcomes
   reach the foreground without a caller runtime.
3. Native (`tests/native_smoke.rs`): `--scenario admission --backend windows`,
   with the Wait, Cancel, timeout, descendants, root-first-exit,
   inherited-job, shutdown and missing-prerequisite scenarios. Each child run
   has its own budget, and every cancel is checked against the 10 s bound.
   Other backends fail closed with "not implemented on this target".

## Evidence

Each increment records its RED run, GREEN run and the mutation that a test
kills in the sections below.

### Increment 1: engine (Windows 11 host, 2026-12-20)

Verified on this host. Nothing here is native Linux or macOS evidence.

- RED: before any engine code, `cargo test -p vfa-engine --test lifecycle`
  failed to compile (17 errors: no `engine::operations`, no `RequestPhase`,
  no `start_process`, no `phase`, no `ReportCompletion::Process`).
- GREEN, from `tools/vfa-tui`:
  - fmt and clippy with `-D warnings`: clean.
  - `cargo test --no-fail-fast`: every binary passes, no failure.
  - `tests/lifecycle.rs`: 8 of 8 pass, on stable and on the 1.97 MSRV.
  - Engine lib: 739 tests pass.
- GREEN, Desktop (README commands, 1.99.1): fmt, clippy over all targets, the
  `native_smoke` clippy and the headless tests all pass.
- Lifecycle tests: prelaunch cancel spawns nothing (marker file, with a
  positive control). Cancel reaps the tree and publishes one outcome
  (`Arc::ptr_eq`, then `AlreadyTerminal`) within the 10 s bound, and the
  Windows descendant is already gone at publish. A late cancel after an exit
  keeps `Exited`. A timeout gives one `Stopped{Timeout}`. A Cancel shutdown
  publishes the stop before its acknowledgment, and a Wait shutdown lets the
  operation finish. The phase moves from queued through running and
  cancelling to terminal. A launch failure is one request's `LaunchFailed`,
  and the host serves the next operation.
- Mutations, each killed by a named test:

  | Mutant | Killed by |
  | --- | --- |
  | Cancel never wakes the stop | 4 lifecycle tests |
  | Launch before the `begin()` check | 5 lifecycle tests and `process_work_cancelled_before_begin_never_launches` |
  | Cleanup failure mapped to `Stopped` | mapping unit tests |
  | A late cancel turns `Exited` into a stop | `a_cancel_racing_a_natural_exit_keeps_exited` |
  | Outcome published without awaiting the reap | `cancel_reaps_tree_once_and_publishes_one_outcome`, through the stream-closed check on every OS |
  | Host returns on Cancel shutdown without the active task | `cancel_shutdown_reaps_before_ack` |
  | Launch failure panics | `launch_failure_is_one_outcome_and_the_host_keeps_serving` |

- An independent review first rejected the increment for test gaps, not code
  defects. The last three mutants above survived, and a mapping test only
  compared a value with itself. Those gaps are closed above.
- Known limit: `cancel_shutdown_reaps_before_ack` alone cannot tell an
  engine reap from the runtime drop's kill-on-close, because dropping the
  runtime also ends the supervisor. Shutdown and cancel share one
  `ProcessWork::run`, and the cancel test kills that mutant.
- Open for the owner: a panic inside the output supervisor gives that request
  `Failed` and the host keeps serving, while a panic in the work task fails
  the host closed. On Unix such a panic can leave descendants, because
  kill-on-drop stops only the root.
- Not verified: the `cfg(not(windows))` paths were reviewed, not compiled or
  run (no Linux target here). CI's Linux and macOS legs will compile and run
  them. Native macOS verification is DEFERRED / UNVERIFIED.
- CI on `de6bd9e3`: Linux CI and the Windows leg passed. The macOS leg failed
  `launch_failure_is_one_outcome_and_the_host_keeps_serving`: a text file with
  the exec bit still started there, because macOS `posix_spawnp` hands an
  ENOEXEC file to `/bin/sh`. The test was wrong, not the engine. On Unix the
  file now loses its exec bit after resolution, and launch-time path
  validation refuses it. This is CI compile-and-test evidence, not native
  macOS acceptance.

### Increment 2: Desktop headless bridge (Windows 11 host, 2026-12-20)

- `EngineBridge::start_process` uses the same local retention check, then
  `EngineClient::start_process` and the existing subscription. `phase` passes
  straight through. The bridge has no new state or logic, and the engine host
  still owns the processes.
- RED: `tests/bridge.rs` failed to compile before the bridge methods existed
  (6 errors, E0599, for `start_process` and `phase`).
- GREEN with the Desktop README commands on 1.99.1: fmt, check, clippy over
  all targets and the `native_smoke` clippy are clean. Headless tests pass:
  bridge 7, engine_contracts 7, process_contracts 5, ui 1.
  `validate:gpui-ci` passes.
- New tests use real helper processes, built from the engine's
  `process_helper.rs`, under GPUI's test executor:
  - An `exit 7` outcome reaches the foreground as the engine's own `Arc`. Its
    phase is `Terminal`, and release frees its slot.
  - A held process is cancelled through the bridge after its streams prove
    the launch. One `Stopped{Requested}` is delivered (`CleanupUnverified`
    off Windows). A second cancel answers `AlreadyTerminal`.
  - The bridge's own cap refuses `start_process` and `build_report` once its
    delivered entries reach the limit, even after another holder released
    them at the engine.
- Mutations, each killed by a named test:
  - no subscription;
  - cancel that releases or does nothing;
  - `phase` fixed to Running or Terminal;
  - a re-built delivery `Arc`;
  - the local cap removed from `start_process` or from `build_report`. Before
    the cap test was added, an independent review found both caps survived.
- GPUI's test scheduler panics after 15 s parked, so a hang in these tests
  fails instead of stalling.
- The non-Windows expectation is type-checked here, not run.
- CI on `69b853bf`: all 11 workflows passed. That covers the macOS engine leg,
  which confirms the launch-failure fix, and the Desktop bridge tests on Linux,
  macOS and Windows runners, where the non-Windows `CleanupUnverified`
  expectation runs. These are CI compile-and-headless results, not native
  acceptance.

### Increment 3: native admission on Windows (Windows 11 host, 2026-12-20)

Native evidence from this Windows 11 desktop session only. Native macOS and
Linux admission are DEFERRED / UNVERIFIED. Every non-Windows backend fails
closed with "not implemented on the `<backend>` target"; none passes or skips.

- RED: before the change, `--scenario admission` was rejected ("Only
  --scenario bootstrap/bridge are implemented").
- Scenario: `native_smoke --scenario admission --backend windows`. In one real
  bootstrap window, through `EngineBridge` on persistent engine hosts and the
  engine's helper, the child observes these steps in order, each by foreground
  delivery and never a sleep:
  1. A Wait shutdown is requested while a root is running. Its ticket stays
     pending until the release file exists. The root then gives
     `Exited{Some(0)}`, reaped and with cleanup verified, retained when the
     ticket resolves.
  2. A timeout gives `Stopped{Timeout}`, reaped and with cleanup verified.
  3. A queued operation cancelled before launch gives `CancelledBeforeStart`
     and no streams.
  4. After the descendant reports it started, a Cancel shutdown gives
     `Stopped{Requested}`, reaped and with descendant cleanup verified, within
     10 s.

  Each host joins off the UI thread before a final native frame closes the
  window. The parent alone decides PASS from the recorded facts.
- GREEN:
  - Desktop README gates on 1.99.1 are clean. Headless tests: bridge 7,
    engine_contracts 7, process_contracts 5, ui 1. `validate:gpui-ci` passes.
  - Native admission passed 3 runs for the implementer, 2 for the
    independent reviewer and 1 for the orchestrator. Every run reported
    backend `windows` on the RTX 5080 with an empty failed-check list.
  - Cancel to terminal was about 1.6 to 2.2 ms. The timeout step was about
    2.05 s for a 2 s timeout.
  - Bootstrap and bridge still pass. No helper or `native_smoke` process was
    left after any run.
- Negative probes: admission on `x11`, `wayland`, `macos`, an unknown or empty
  backend, and a direct child call all exit 1 and write no evidence. An
  unknown scenario fails.
- Review: the first independent review rejected the scenario. Three mutants
  passed the parent check:
  - the Wait step's cleanup facts set false;
  - an impossible 5 ms elapsed time;
  - a cancel issued before the descendant was seen, caught only by a race.

  The fix requires cleanup facts on every launched step and a running Wait
  shutdown with a pending ticket. It adds a timeout lower bound, ordered
  timestamps, null I/O and protocol errors, and a check of the child's times
  against the parent's own clock. The second review accepted it. These
  mutants now fail with a named check: 2a, 2c, 5, 1a, a Wait requested
  before `waiting`, a late cancel, a missing `io_error` key, and inflated
  completion times.
- Limits, also in the README:
  - The evidence is self-reported by the child. A plausible fabricated
    elapsed time survives (seen in review); impossible values are rejected.
  - The cleanup flags are the engine's own verdicts. There is no independent
    OS process census, which would need new unsafe code or a dependency.
  - The in-step order checks mostly guard the probe's own sequence.
  - Recorded phases are read just before each request.
  - Elapsed times include queueing and launch.
  - Root-first-exit, inherited-job and missing-prerequisite native scenarios
    from the increment plan were not built.
    Note (2026-12-22, sixth round): they are now built, the last one only as
    a missing executable. `admission` has six steps and runs them a second
    time inside a kill-on-close job owned by the parent. The evidence is still
    largely self-reported by the child, with no independent process census of
    the first run. See evals/windows-native-continuation.md,
    "Sixth round on 1.100.1 (2026-12-22)".
- Pre-existing, outside this increment: the bridge scenario records
  `runtime_stopped` and `engine_host_joined_off_foreground` as literals that
  are true by construction, and the parent judges them. Left unchanged.
- CI: the Rust jobs for `686aa995` were cancelled by the next push.
  `e643ec24` carries the same code, and all 11 of its workflows passed,
  including the macOS and Windows compile and headless jobs and the
  non-blocking native-runner probe. That is CI evidence, not native macOS or
  Linux acceptance.

## Owner ruling, PR #271 decision 2 (2026-12-20): fail the host closed

This answers the open item from increment 1. A panic of the output supervisor
is a host-level failure, handled by the existing host failure mechanism, with
no new lifecycle state machine. The required properties:

- New execution admission stops.
- Outstanding requests resolve exactly once.
- Known terminal outcomes and evidence are preserved.
- Cleanup is attempted through existing process ownership.
- Verified cleanup is never claimed without an observation.
- Successful shutdown is never acknowledged prematurely.
- Ordinary launch failures stay request-local.

Deterministic regression tests must cover an active request, queued
requests, refusal of later admission and descendant cleanup uncertainty.


### Implementation and evidence (2026-12-20)

- `ProcessWork::run` still returns `Err` only when the output supervisor
  failed. The process task now hands that back as
  `WorkResult::SupervisorFailed`. `run_host` takes it down the same branch
  as a panicked work task's `JoinError`. That branch marks the host failed
  and raises shutdown, which stops admission. It publishes one `Failed` to
  the active request and drains every queued request to `Failed`. The
  shutdown result is the failure, never success. No new state or lifecycle
  exists. A launch failure is still `Ok(LaunchFailed)`, so it stays that
  request's outcome.
- Cleanup is whatever the supervisor's drop does with the child and the
  Windows job it owns. The failed request gets `Failed` with no process
  facts, never a terminal that claims a stop.
- Test seam: a `#[cfg(test)]` trigger on `ProcessWork` calls a
  `#[cfg(test)]` `abort_supervisor` once streams are delivered. The abort
  ends the supervisor task with a cancelled `JoinError`, not a panic.
  `wait()` treats every join error the same way, so the path it drives is
  the panic path. The difference is recorded here, not hidden.
- Test `supervisor_failure_fails_the_host_closed` (engine runtime unit
  tests) uses a real helper whose descendant is still running. It covers:
  - an earlier `Exited{0}` outcome, which stays retained unchanged;
  - an active request, which gets one `Failed`, the same `Arc` on repeat
    observation, and `AlreadyTerminal` on cancel;
  - a queued request, which gets `Failed` and has no streams;
  - a request cancelled before launch, which keeps `CancelledBeforeStart`;
  - later admission, which is refused with `Stopped`;
  - shutdown and join, which both return the failure;
  - stream senders, which are closed.
- Descendant cleanup is observed, not asserted. On this host the
  descendant had exited by the time it was sampled. That sample is taken
  after the host join and the later checks, not at the acknowledgment, so
  it does not show the descendant was gone when the acknowledgment arrived.
  The engine itself observed no kill, so it claims none. Correction: an
  earlier version of this entry said "at the failed acknowledgment", which
  the test never measured. An independent review found this.
- Mutation:
  - Publishing the supervisor failure request-locally: the test fails,
    because admission is not refused.
  - Turning a launch failure into a work failure:
    `launch_failure_is_one_outcome_and_the_host_keeps_serving` fails.
- Workspace tests pass 1539 with 0 failures. fmt, clippy and the Desktop
  `cargo check` are clean, and the Desktop bridge tests pass 7.
- Provenance: the code was ported from the stopped implementer's stash
  after this review. The stash itself remains unreviewed.
- Correction (same day): CI's Linux `Gate` failed `cargo fmt --all --check`
  on `4ac17411` and on the commits after it. The ported unit test declared
  `fixture_dir` and `windows_process` with `#[path]` inside `mod tests`.
  Those paths pass through `src/engine/runtime/tests/`, which does not exist.
  Windows resolves the `..` segments lexically, so the local gates passed;
  Linux does not. Both modules are now declared at file level, relative to
  `src/engine/`. Under WSL's Linux path resolution the old path fails and the
  new one resolves, and `cargo fmt --all --check` exits 0 there.
- Second CI finding (same day): with the format check fixed, Linux `Gate`
  failed `cancel_shutdown_reaps_before_ack` (`tests/lifecycle.rs`). After a
  Cancel shutdown request, admission answered `Stopped` where the test
  required `ShuttingDown`. Nothing holds a Cancel shutdown open, so the
  runner killed, reaped and stopped the host while the test thread was
  still resolving the next `ProgramSpec`. This is a race in the test since
  `de6bd9e3`, not an engine fault: both answers refuse admission. The Cancel
  test now accepts either answer and prints the result otherwise. The Wait
  test keeps requiring `ShuttingDown` exactly, because its host is held open
  by the release file. A mutant that drops the `ShuttingDown` checks still
  refuses through the closed channel, so the widened Cancel test cannot see
  it; the strict Wait test fails on it. All 8 lifecycle tests pass in each
  of 5 unfiltered local runs.
