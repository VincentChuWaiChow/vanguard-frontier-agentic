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

