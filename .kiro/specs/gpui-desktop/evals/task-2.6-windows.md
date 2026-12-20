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
