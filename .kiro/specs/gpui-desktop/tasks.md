# Implementation Plan: GPUI Desktop

Status: ENGINE PREPARATION VERIFIED; FULL NATIVE TASKS PENDING.

Note (2026-12-10): this headline covers the scoped engine and Linux
preparation slices only. Apart from the scoped completions of 1.1-1.3, 4.1, 4.2
and 5.1 described below, it is not a claim that any full task, or the desktop
alpha, is complete. `requirements.md` is frozen at the SHA-256 below, and its
status prose predates the 2026-11-10 approvals of the requirements and the
design recorded in `.workflow/ultracode/gpui-desktop/state.json`.

Current installation continuation: the user authorized local prerequisites for
the installation-blocked tasks. The four Linux development packages are now
installed; locked Desktop checks, UI/engine tests and X11/Wayland bootstrap pass
locally on WSLg's software renderer. Windows native bootstrap evidence now exists on the
Windows 11 reference host the owner chose (2026-12-18, hardware rendering; evals/task-8.2.md);
every other Windows obligation is listed as UNVERIFIED in `evals/windows-unverified.md`. macOS
has CI bootstrap probe evidence only (`macos-15`); native macOS evidence remains pending. Earlier
no-install restrictions below describe the historical engine-only waves, not
this continuation. See `evals/installation-prerequisites.md`. Full tasks remain
unchecked until their actual criteria and native dependencies pass, except the
scoped completions of 1.1-1.3, 4.1, 4.2 and 5.1 described below.
The user subsequently authorized committing/pushing this delivered continuation;
that authorization does not waive any incomplete native or dependency gate.
The user subsequently approved a Linux-only task 1.5 foreground-bridge
preparation while leaving full tasks 1.4/1.5 unchecked. This admits only the
existing report host's GPUI adapter and scoped native round-trip proof, with no
installation, dependency upgrades, commits or pushes. See
`evals/task-1.5-linux-foreground.md`.

Note (2026-12-10): the WSLg results above are WSL results, not native Linux
runtime verification, observed at Desktop lock `e3cf2952` and toolkit
provenance `6ecf254c`; the RustSec refresh `e41c81ef`, the merge `d963bacb` and
the provenance re-pin `c15c5515` later changed both (`799fed1a`, `9646aeba`),
`8ead01f2` changed them again (`ec550290`, `1920e65b`), and the WSLg bootstrap
was not repeated at any later lock. The user
later requested committing and pushing the delivered foreground slice,
published as `75bc8a1c`
(`.workflow/ultracode/gpui-linux-foreground-bridge/final-report.md`); that does
not waive native or full-task gates. At Desktop lock `799fed1a`, a Linux
container with toolchain 1.99.1 ran `check --all-targets`,
`clippy --all-targets -- -D warnings` and `test --test ui`, and they passed. The
lock is now `ec550290` (serde 1.0.230, since 1.0.229 is yanked, and heapless
0.9.4, which fixes nine unsound advisories). At that lock, a Linux x86_64
container with 1.99.1 ran `fmt --check`, `check --locked --all-targets`,
`clippy --locked --all-targets -- -D warnings`,
`clippy --locked --test native_smoke -- -D warnings` and `test --locked` (all
ordinary headless tests, including the ten shared engine cases), and they pass
(evals/task-8.2.md). The X11/Wayland bootstrap was not re-run at any of these
locks.

Tasks 1.1-1.3, 4.1, 4.2 and 5.1 retain their scoped completion evidence, which
records the state when each closed; the subsequent 3.1 compatibility fix clears the
known 17/11 library failures those records mention, and both full local engine suites pass. Full native gates remain pending. The user authorized preparation
that requires no installation: engine-core portions of 1.5, reusable cases for 1.6
and static CI contracts for 8.2. These are partial slices, not dependency bypasses
or completion of those tasks. Full dependencies below remain unchanged; task 1.4
and native/foreground/both-lock execution remain pending. Separate local no-reply
commits are authorized; no push, installation or remote CI execution. Impeccable
visual and portable-path constraints remain unchanged.
The current wave separately admits typed process/helper preparation for 2.1 and
Node apply/protocol preparation for 5.2. These do not complete their full tasks.
The subsequent executable-task request also admits isolated Rust consumer
preparation for 5.2, without changing any full-task dependency or native gate.
The explicitly approved 3.1 engine wave also includes the shared loader/store
captured-byte consistency fix; it does not complete native/full dependencies.
Architecture and scope come from these frozen approved inputs:

The user subsequently approved three more no-install engine preparations:
3.4 structured governance input quality, 4.3 evidence-only admission/recovery
(including narrow journal queries), and the 3.2 owned-watcher continuation.
The current contract is `evals/no-install-continuation.md`; the approved engine
implementation and local verification are complete. No full task/dependency or native completion is
implied. Installation and real helper execution remain unauthorized; the later
explicit commit/push request authorizes publication of this delivered wave only.

Owner ruling (2026-12-20), Windows-first Desktop development: Windows 11 is now
the primary native development environment, and the completed Linux work stays.
Native macOS verification is DEFERRED / UNVERIFIED because no Apple hardware is
available; existing macOS CI compilation and diagnostics stay, with no extra
paid macOS runs. WSL results are never native Linux acceptance. Authorized, in
order: (1) the Windows-applicable prerequisites of 2.6 (lifecycle races,
cancellation, timeout, descendant cleanup, exactly one terminal outcome);
(2) those of 4.7 (real worker cancellation, SQLite interruption, writer drain,
acknowledged shutdown); (3) once those Windows contracts pass, scoped
preparation of 6.1, 6.2 and 6.3, one after another, each subject to its
applicable dependencies. Missing implementation is not the same as missing
cross-platform verification. One shared engine and architecture: only genuinely
platform-specific behaviour is isolated, with no Windows-only forks, duplicated
business logic, mock production services or temporary execution paths. Every
task's acceptance criteria and dependencies below are unchanged; incomplete
tasks stay unchecked, including 5.4 and 8.2. No merge, publication or release.

- Requirements SHA-256: `490b95ba21dcf9d6ec6ca803586afd785f1803287c38f0193bed053701e31160`.
- Design SHA-256: `2e15f6835d3dc7cc2e2ecd59a919e5f7cc0ddb490edd5b56a00f804a2521d3d0` (re-approved 2026-12-22 by the owner, as a scope given before this text was written, for the D1/D13 shared-workspace amendment, root `tools/Cargo.toml`; previously `1f9533e3`, re-approved 2026-12-13 by the owner, in principle and subject to that gate update and its verification, for the D1 three-crate `vfa-engine` packaging amendment; before that `3e4c7c15`, re-approved 2026-12-11 by the owner for the A9 D6 "Modes" amendment, extended the same day to skill overwrites, after 2026-12-10's `37c440bb`; first approved on 2026-11-10 as `33a22ec8`).

## Completed no-install work

The user accepted publication of the delivered engine-only slices. These checked
items record that completed scope; they do not certify the unchecked full native
tasks or bypass their dependencies.

Note (2026-12-10): task 2.4's engine preparation (`evals/task-2.4.md`) was also
published, in `d3a45cd6`, but this record holds no acceptance of it, so it is
not listed; the checked 2.5 slice rests on it.

- [x] Task 2.5 engine preparation: bounded stateful streaming redaction and safe projection.
- [x] Task 3.2 engine preparation: shared search, reload freshness and stale-result rejection.

  Note (2026-12-10): refresh semantics were corrected after this record. A
  collection that was unavailable and becomes partial is published as a cold
  load publishes it, and an unchanged refresh keeps the published snapshot.
  Regression pins for R3.2, R3.5 and R4.1 were added in
  `tools/vfa-tui/tests/catalog_session.rs` (R3.5:
  `mcp_and_rule_text_matches_id_name_and_summary_in_documented_order`).

- [x] Task 3.3 engine preparation: dependency findings and confined integrity reads.
- [x] Task 3.4 engine preparation: structured scan quality and honest governance provenance.

  Note (2026-12-10): last-good data is kept for the whole report, not per
  section. When some sections fail on a refresh that has last-good data, the
  whole snapshot is STALE and shows the whole last-good report; without
  last-good data, mixed sections already aggregate to `PARTIAL`. Per-section
  staleness (STALE sections beside current ones, aggregated as `PARTIAL`) and
  scoring over only the successful subset of inputs are pending in full 3.4
  and 6.5.

- [x] Task 4.3 evidence-only preparation: committed admission, bounded retries and owner-locked recovery.

  Note (2026-12-10): the retry cap in this record (`MAX_EVIDENCE_RETRIES = 3`)
  was removed. The bound is now one pending evidence event. A transient failure
  can be retried until the store recovers; a permanent error still stops for
  operator correction.

- [x] Task 3.2 owned-watcher continuation: reliable rescan, source guards and observed async cleanup.

## Tasks

- [ ] 1. Compatibility foundation and native bootstrap

- [x] 1.1 Capture executable compatibility fixtures
  - Depends: none
  - Paths: tools/vfa-engine/tests/core_contracts.rs; tests/integration/headless_reports.rs; tests/fixtures/compatibility/ under tools/vfa-tui
  - Design: D1, D9, D12
  - Requirements: R11.1, R11.3, R11.4, R11.6
  - Verification: V1, V2
  - Checks: C1
  - Positive: Capture reviewed public imports, actual data envelopes, caller version, stdout/stderr, exit codes and legacy data effects.
  - Negative: Missing fixtures and wrong-envelope/exit/schema mutants fail; normalize only declared volatile fields.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-1.1.md; targeted fixtures pass. User requested completion with seventeen reproduced existing failures recorded; the full C1 gate is still not green.
  - Note (2026-12-10): the Requirements field was narrowed from `R11.1, R11.3-R11.6` because 1.1 has no script-delegation fixture. R11.5 stays with 5.1, and within the `R11.1-R11.6` ranges of 1.3 and 8.2.

- [x] 1.2 Introduce the default-terminal feature boundary
  - Depends: 1.1
  - Paths: tools/vfa-tui/Cargo.toml; tools/Cargo.lock; tools/vfa-tui/src/lib.rs; tools/vfa-tui/tests/check_feature_boundary.py; terminal-dependent module/test gates
  - Design: D1, D12, D13
  - Requirements: R11.1-R11.4, R12.6
  - Verification: V1, V2
  - Checks: C1, C2
  - Positive: Default builds preserve public paths and CLI/TUI; no-default library excludes presentation dependencies and binary requires terminal.
  - Negative: Closure assertions detect terminal/GPUI leakage; do not hide domain tests or invalidate package contents to compile.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-1.2.md; boundary checks and default compatibility pass; full suites retain the reproduced baseline failures, not a green C1/C2 claim.

- [x] 1.3 Separate pure report requests from the CLI wrapper
  - Depends: 1.1, 1.2
  - Paths: tools/vfa-engine/src/headless/; tools/vfa-engine/src/models/report.rs; tools/vfa-tui/tests/report_service_contracts.rs
  - Design: D1, D9, D12
  - Requirements: R10.3, R11.1-R11.6
  - Verification: V1, V2, V4
  - Checks: C1, C2, C3
  - Positive: ReportRequest/service returns owned results with explicit producer identity and preserves executable legacy format/persistence behavior.
  - Negative: Detect service stdout/global-subscriber side effects, changed producer/envelope, exit-code drift or silent data-policy changes.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-1.3.md; owned service and preserved CLI effects verified in both feature modes; exact existing 17/11 full-suite failures remain non-green.

- [ ] 1.4 Pin the GPUI bootstrap and native test entry points
  - Depends: 1.2
  - Paths: tools/vfa-desktop/Cargo.toml; Cargo.lock; rust-toolchain.toml; src/main.rs; tests/ui.rs; tests/native_smoke.rs; provenance/toolkit.json under tools/vfa-desktop
  - Design: D1, D3, D4, D12, D13
  - Requirements: R12.1-R12.2, R12.4-R12.6, R16.1-R16.2, R16.8-R16.9
  - Verification: V1, V8, V10
  - Checks: C2, C4, C5
  - Positive: Record exact Kit/snapshot/source/checksum and verified toolchain graph; compile Root/assets and same-version test imports with actual backend metadata.
  - Negative: Normal graph excludes Fast/WebView/shell/test-support; renderer/prerequisite absence is diagnostic, not a successful skipped native launch.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-1.4.md; pinning/provenance and normal dependency checks pass; compilation stopped at missing host prerequisites. Native/UI checks remain unverified and this task stays unchecked.
  - Installation continuation: evals/installation-prerequisites.md supersedes the local prerequisite/compile gap: locked checks, strict lint, actual UI callback/mutant and WSLg X11/Wayland bootstrap pass (WSL results at Desktop lock `e3cf2952`, not native Linux; the bootstrap was not repeated at the current lock). Native smoke uses the pinned SDK's test-support painted-quad observation without enabling benchmark features. macOS/Windows and later admission remain unverified; full task unchecked.
  - Windows host (2026-12-18, owner decision as recorded in evals/task-8.2.md): on the Windows 11 reference host the locked Desktop fmt/check/clippy gates and headless tests pass (16 tests; `cfg` gates compile out the Linux/FreeBSD-only `startup` target, four Unix- or Linux-only engine cases and one Unix-only process case, and compile in the Windows-only batch-file rejection case) and `native_smoke --scenario bootstrap --backend windows` passes twice on hardware rendering: native runtime verification, bootstrap scope (R12.5), recorded in evals/task-8.2.md. Windows UI callback mutants, packaged launch (V10) and admission remain UNVERIFIED (evals/windows-unverified.md); macOS has CI probe evidence only; full task unchecked.
  - Note (2026-12-18): the Windows `native_smoke` bootstrap above was taken at Desktop lock `f9a775c9...`. The Desktop `Cargo.lock` changed afterwards (`f8becddc...` at `1f19f37e`, with `toolkit.json` re-pinned at `c3400978`), and the bootstrap was not repeated at any later lock until 2026-12-19, when it ran twice at `f8becddc...` with `PASS` (evals/task-8.2.md). The Desktop gates and the 16 headless tests did run again on this host at the later lock (evals/windows-native-continuation.md, tasks 2.3, 3.1 and 4.4).
  - Note (2026-12-22): two items the Windows host entry above lists as UNVERIFIED have later evidence. The UI callback mutant was verified on the reference host on 2026-12-19 (headless test-platform evidence, not native input; evals/windows-unverified.md), and `native_smoke --scenario admission --backend windows` passed there on 2026-12-20, Windows only and partial (self-reported child evidence, three native scenarios not built; see the task 2.6 note and evals/task-2.6-windows.md). Packaged launch (V10) remains UNVERIFIED; full task unchecked.
  - Note (2026-12-22, sixth round): a first Windows R12.4 case now passes: on a non-interactive window station the application exits with code 1 and a diagnostic. DirectX/DXGI device failure, no monitor, renderer creation failure and a hosted CI run stay UNVERIFIED; this task stays open. See evals/windows-native-continuation.md, "Sixth round on 1.100.1 (2026-12-22)".

- [ ] 1.5 Implement the persistent engine host and foreground bridge
  - Depends: 1.2, 1.3, 1.4
  - Paths: tools/vfa-engine/src/engine/contracts.rs; tools/vfa-engine/src/engine/runtime.rs; tools/vfa-engine/tests/runtime_bridge.rs; tools/vfa-desktop/src/engine_bridge.rs; tools/vfa-desktop/tests/bridge.rs
  - Design: D2, D3, D10
  - Requirements: R9.1, R9.4, R9.7, R9.9, R11.2
  - Verification: V6, V8
  - Checks: C2, C3, C4
  - Positive: Define shared D10 IDs/events and typed commands/results; one long-lived Tokio host serves bounded commands and priority cancellation with actual GPUI foreground round trip.
  - Negative: Saturated/disconnected queues cannot starve cancel; no per-click runtime, UI-thread join or dropped-future-as-cleanup assertion.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Engine-only host/report bridge and its core tests may proceed after 1.2/1.3. GPUI foreground wiring, native round trip, broader D10/session models and full task completion still require 1.4 and subsequent integration.
  - Preparation evidence: evals/task-1.5.md; engine-only runtime/report contracts, strict lint and package checks pass; exact baseline failures remain and full task/native foreground stay pending.
  - Note (2026-12-10): those baseline failures are the 17/11 set recorded then; the later 3.1 compatibility fix cleared them (evals/task-3.1-catalog-compatibility.md).
  - Linux foreground continuation: The separately approved report-only GPUI adapter has bounded, explicitly released subscriptions, weak foreground delivery and independent cancellation/shutdown. Scoped headless/native evidence is in evals/task-1.5-linux-foreground.md; it is historical (WSLg runs at `75bc8a1c`, not repeated after later Desktop and engine changes). Full cross-platform bootstrap, complete D10/session contracts and application/process lifecycle remain pending; full task unchecked.
  - Windows foreground continuation (2026-12-18): `native_smoke --scenario bridge` now also accepts the `windows` backend on a Windows x64 MSVC host and maps a `Win32` handle; on the Windows 11 reference host it passes twice (6 painted quads, report delivered, runtime stopped, host joined off the foreground thread), wrong-host backends exit 1, and the WSLg X11/Wayland bridge still passes (WSL, not native Linux). Native runtime verification of the bridge on Windows (R12.5); macOS and native Linux remain. Evidence: evals/windows-native-continuation.md. Full task unchecked.
  - Note (2026-12-18): the Windows bridge runs were taken at Desktop lock `f9a775c9...`; the lock later changed (`f8becddc...` at `1f19f37e`; `toolkit.json` re-pinned at `c3400978`). The bridge scenario ran again twice at `f8becddc...` on 2026-12-19 with `PASS` (evals/task-8.2.md).

- [ ] 1.6 Run shared behavioral contracts under both consumer lock graphs
  - Depends: 1.1, 1.3, 1.4
  - Paths: tools/vfa-engine/tests/support/engine_cases.rs; tools/vfa-engine/tests/core_contracts.rs; tools/vfa-desktop/tests/engine_contracts.rs
  - Design: D1, D9, D12, D13
  - Requirements: R11.1, R11.3, R11.6, R16.2
  - Verification: V1, V2, V3, V4
  - Checks: C1, C2, C3, C4
  - Positive: Reuse fixed independent engine cases under TUI and Desktop lockfiles with explicit fixture roots; each subsequent shared portability fix adds its regression to both runs.
  - Negative: Compile-only graph checks or only-TUI test results cannot pass parity; missing fixtures, different producer/schema semantics and missing second-graph regressions fail.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Extract the existing independent core cases and add both consumer wrappers after 1.1/1.3. Execute TUI default/no-default cases locally; Desktop execution under its own lock remains unverified until 1.4. Syntax or metadata checks do not prove parity.
  - Preparation evidence: evals/task-1.6.md; five shared cases pass in both TUI modes; Desktop wrapper added but second-graph execution remains unverified. Full task unchecked.
  - Installation continuation: all six current shared cases, including the later SAP regression, now pass under the Desktop lock and both TUI modes (observed at Desktop lock `e3cf2952`; the lock has since changed to `3619ae14`, `799fed1a` and now `ec550290`). See evals/installation-prerequisites.md. Full dependency/native completion is not inferred; full task unchecked.
  - Special-file continuation (2026-12-10): four shared cases were added: FIFO, directory and symlink handling with error classification for integrity, registry and policies, plus integrity hashing of a listed file past the reader's size cap. All ten shared cases pass under Desktop lock `ec550290` with toolchain 1.99.1 and in both TUI modes; the special-file cases failed on `42c3bcd3` by bounded timeouts, and the oversize case failed on the capped draft. Linux x86_64 only. Evidence: evals/task-1.6.md. Full task unchecked.
  - Integrity follow-up (2026-12-10, corrected 2026-12-11): on Unix a listed FIFO or device that opens now fails integrity with no hash; the code does not read it, and the tests pin only that it is not read to its end. The special-file continuation reported it missing with exit 0. For a FIFO or device whose bytes, read to their end, differ from the listed ones, such as the null device in place of a non-empty listed file, this restores the exit 1 of `develop` and `42c3bcd3`. A listed path whose open still returns `WouldBlock` when its retries end (on Linux, a lease still held, or another `EAGAIN` such as a fanotify denial) also fails now with no hash, and, for a regular file, counts as unreadable for report quality; the continuation reported a leased file missing with exit 0, even when tampered. Other shapes go from exit 0 on `develop` and `42c3bcd3` to exit 1: a FIFO or device that yields exactly the listed bytes, a device that fails on read or streams without end, a FIFO whose writer streams without end, an untampered file whose lease another process keeps taking again, and a file whose opens a fanotify listener denies with `EAGAIN`. Under such a lease the registry or policies file makes the report and `--validate-config` exit 2 after about 46 s (since `49bb9d2c`), and any catalog file the report loads (probed: `catalog/asset-integrity.json` and `catalog/skills.json`) makes the report exit 3 (since `1da390e7`), where `develop` exits 0; a FIFO at `catalog/skills.json`, which hung `develop`, exits 3 at once. All are fail-closed; the owner approved these enumerated changes under R11.3 on 2026-12-11 (not a blanket waiver; see evals/task-1.6.md, Owner decision), and the about 93 s double lease wait for a leased catalog file also listed for integrity is a non-blocking performance follow-up. A socket, a directory, or an unreadable or absent path stays missing. The changed shared special-file case failed on the previous code and passes under Desktop lock `ec550290` and in both TUI modes. A shared Linux case pins the lease rule, exit 1 and UNAVAILABLE quality under both locks (R11.6), and a report-service test pins CURRENT quality for a null-device row. A CLI test pins the device exit in the TUI graph only, and a Linux row pins missing for a failed read. Linux x86_64 only. Evidence: evals/task-1.6.md. Full task unchecked.

- [ ] 2. Native process and runtime feasibility

- [ ] 2.1 Define portable process contracts and the controlled helper
  - Depends: 1.2, 1.5, 1.6
  - Paths: tools/vfa-engine/src/subprocess/; tools/vfa-engine/tests/support/process_helper.rs; tools/vfa-engine/tests/support/process_cases.rs; tools/vfa-engine/tests/process_contracts.rs; tools/vfa-desktop/tests/process_contracts.rs
  - Design: D5, D7, D10
  - Requirements: R9.1-R9.3, R9.8, R12.3, R15.3-R15.5
  - Verification: V6, V11
  - Checks: C2, C3, C6
  - Positive: Typed ProgramSpec and owned handles/control use a portable std-only helper for descendants, delayed exits and output modes.
  - Negative: Injection-like argv stays literal and invalid encoding fails; temporary helper compilation cannot create publish-invalid binary targets.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Typed ProgramSpec/additive launcher and finite std-only helper may proceed using verified core/runtime portions; native/both-consumer and full task dependencies remain pending.
  - Preparation evidence: evals/task-2.1.md; real typed launches/finite helper and package checks pass in engine modes; native/full dependencies remain pending and full task unchecked.
  - Finite-tree continuation: The already permitted std-only fixture now exercises bounded, fully joined parent/child/grandchild chains with actual exit observations. Evidence: evals/task-2.1-finite-tree.md. This is not OS descendant ownership or full task completion.
  - Shared ProgramSpec continuation: The user's subsequent continue/commit/push request admits test-only extraction into tools/vfa-tui/tests/support/process_cases.rs and a tools/vfa-desktop/tests/process_contracts.rs wrapper. Existing validation/native-representation cases and a finite direct-command fixture execute under both consumer locks. Async executor/tree/cancellation parity, native OS ownership and full dependencies remain pending. Evidence: evals/task-2.1-dual-lock.md; full task unchecked.
  - Note (2026-12-22, sixth round): new Windows cases cover an unpaired-surrogate executable name, refused drive-relative paths and UNC forms through the local administrative share, through `ProgramSpec::command()` and not the Job launcher; this task stays open. See evals/windows-native-continuation.md, "Sixth round on 1.100.1 (2026-12-22)".

- [ ] 2.2 Implement and verify Unix descendant ownership
  - Depends: 2.1
  - Paths: tools/vfa-engine/src/subprocess/executor.rs; tools/vfa-engine/src/subprocess/signal.rs; tools/vfa-engine/src/subprocess/unix.rs; tools/vfa-engine/tests/process_contracts.rs
  - Design: D7, D10, D11
  - Requirements: R9.3, R9.8, R11.6, R14.4
  - Verification: V6
  - Checks: C1, C3, C6
  - Positive: Observe TERM/grace/KILL cleanup including root-first exit on both native Linux and macOS; retain ownership until descendants terminate.
  - Negative: Repeated cancellation, timeout races, escaping descendants and PID reuse cannot yield false clean cancellation; stop admission on unsupported ownership.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 2.3 Implement the Windows owned Job and structured launcher
  - Depends: 2.1
  - Paths: tools/vfa-tui/Cargo.toml; tools/Cargo.lock; tools/vfa-engine/src/subprocess/windows.rs; tools/vfa-engine/tests/process_contracts.rs
  - Design: D5, D7, D11
  - Requirements: R9.3, R12.3, R15.3-R15.5
  - Verification: V6, V11
  - Checks: C2, C3, C6
  - Positive: Native MSVC tests prove Job ownership, no breakaway, failure cleanup, native quoted/Unicode argv and inherited-job behavior.
  - Negative: Assignment/creation-window failure and root-first exit leave no unobserved live descendants; no direct-child-kill or shell-string substitute.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 2.4 Bound output and separate protocol from display loss
  - Depends: 2.1
  - Paths: tools/vfa-engine/src/subprocess/executor.rs; tools/vfa-engine/src/subprocess/stream.rs; tools/vfa-engine/tests/output_budget.rs; tools/vfa-engine/src/subprocess/bounded.rs; tools/vfa-engine/src/subprocess/mod.rs; tools/vfa-engine/tests/support/process_helper.rs
  - Design: D6, D7
  - Requirements: R9.4-R9.6, R14.5
  - Verification: V5, V6
  - Checks: C2, C3, C6
  - Positive: Chunk reads share one measured 8 MiB budget across streams/framing/tail; protocol hooks precede lossy display and terminal delivery is reliable.
  - Negative: 64 MiB unterminated output and slow/disconnected UI cannot grow buffers, deadlock drain or discard terminal/effects evidence silently.
  - Installation-free preparation: User explicitly approved a new additive engine-output wave: real bounded byte readers, shared raw budget, protocol-before-display and reliable completion. Preserve legacy capture, native/full dependencies and the unchecked task. Evidence: evals/task-2.4.md; no installation, commit or push.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2026-12-22, sixth round): the Windows abandoned-pipe path is now tested, with the test process holding both write ends; a single held pipe is not covered and the R9.8 question is unchanged. This task stays open. See evals/windows-native-continuation.md, "Sixth round on 1.100.1 (2026-12-22)".

- [ ] 2.5 Implement bounded stateful streaming redaction
  - Depends: 2.4
  - Paths: tools/vfa-engine/src/security/redact.rs; tools/vfa-engine/src/security/sanitize.rs; tools/vfa-engine/src/subprocess/bounded.rs; tools/vfa-engine/src/subprocess/executor.rs; tools/vfa-engine/tests/streaming_redaction.rs
  - Design: D5, D6, D7, D11
  - Requirements: R9.5-R9.6, R15.5-R15.6
  - Verification: V6, V11
  - Checks: C1, C3, C6
  - Positive: Documented secret patterns stay suppressed across chunks/lines without buffering entire secret spans; raw protocol remains internal.
  - Negative: Long or unterminated PEM, oversized ambiguous tokens, EOF and cancellation disclose no recognized pending secret; conservative loss is marked.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: User approved engine-only streaming redaction and additive safe transport projection. Legacy raw transport remains internal/unredacted; bounded state, protocol preservation and loss checks are evaluated in evals/task-2.5.md. Native/full dependencies remain pending; full task unchecked.

- [ ] 2.6 Integrate lifecycle races and the native feasibility barrier
  - Depends: 1.4, 1.5, 2.2, 2.3, 2.4, 2.5
  - Paths: tools/vfa-engine/src/engine/operations.rs; tools/vfa-engine/tests/lifecycle.rs; tools/vfa-desktop/tests/bridge.rs; tools/vfa-desktop/tests/native_smoke.rs
  - Design: D3, D7, D10, D11, D12, D13
  - Requirements: R9.1-R9.9, R12.1-R12.2, R14.4, R16.9
  - Verification: V6, V8, V10
  - Checks: C3, C4, C5, C6
  - Positive: Serialize exit/cancel/timeout into one outcome; real native bootstrap/bridge Wait or Cancel reaps and drains before runtime/window exit on all targets.
  - Negative: Prelaunch cancellation spawns nothing; duplicate/late events and cleanup uncertainty never pass admission. Durable journal recovery is completed in 4.3.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Windows-applicable prerequisites (2026-12-20; note added 2026-12-22): the Windows-applicable lifecycle prerequisites are implemented, and `native_smoke --scenario admission --backend windows` passed 6 runs on the reference host. The evidence is self-reported by the child, with no independent OS process census. The root-first-exit, inherited-job and missing-prerequisite native scenarios were not built. Native macOS and Linux admission are DEFERRED/UNVERIFIED. Evidence: evals/task-2.6-windows.md. Full task unchecked.
  - Note (2026-12-22, sixth round): Windows `admission` now includes root-first-exit, inherited-job and a missing executable (not a missing renderer or toolchain), still largely self-reported by the child. This task stays open. See evals/windows-native-continuation.md, "Sixth round on 1.100.1 (2026-12-22)".

- [ ] 3. Reusable catalog and governance services

- [ ] 3.1 Implement source identity and immutable catalog snapshots
  - Depends: 1.2, 1.5, 2.1
  - Paths: tools/vfa-engine/src/engine/session.rs; tools/vfa-engine/src/engine/snapshot.rs; tools/vfa-engine/tests/session_contracts.rs
  - Design: D2, D10, D11
  - Requirements: R1.1-R1.6, R2.1-R2.6, R11.4, R15.1
  - Verification: V3, V11
  - Checks: C2, C3
  - Positive: Reuse loader/models with canonical native identity, epochs, honest collection status and stable entity IDs; reject source replacement for every nonterminal state.
  - Negative: Invalid markers, malformed collections and duplicate IDs remain named failures; browse triggers no helper, target write or network request.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: User approved engine-only source/session/snapshot work and the two-file loader/store consistency extension. Exact-root native identity, immutable catalog quality/provenance and bounded source-switch guards pass targeted contracts; captured-byte hashes reuse existing parsers. Evidence: evals/task-3.1.md. Full task stays unchecked; native/full dependencies and historical parallel-profile stability remain explicit gaps.
  - Validation closure: Current canonical SAP providers are now supported without relaxing unknown-provider rejection. Both complete local Cargo suites pass; engine dependency boundaries pass under both locks. Actual Desktop engine-contract compilation still fails at missing pkg-config/fontconfig prerequisites. Evidence: evals/task-3.1-catalog-compatibility.md; no native/dependency completion or Git publication inferred.
  - Note (2026-12-10): the compilation failure above is historical. The later installation continuation ran the six shared engine cases under the Desktop lock and they passed (evals/installation-prerequisites.md, observed at lock `e3cf2952`). The dependency-boundary result above was also recorded at Desktop lock `e3cf2952`; the lock is now `ec550290`.

- [ ] 3.2 Unify search, reload and stale-result rejection
  - Depends: 3.1
  - Paths: tools/vfa-engine/src/search/; tools/vfa-engine/src/catalog/store.rs; tools/vfa-engine/src/catalog/watcher.rs; tools/vfa-engine/src/engine/catalog.rs; tools/vfa-engine/src/engine/session.rs; tools/vfa-engine/src/engine/snapshot.rs; tools/vfa-engine/tests/catalog_session.rs; tools/vfa-engine/tests/watcher_lifecycle.rs
  - Design: D2, D3, D10, D11
  - Requirements: R1.5, R3.1-R3.7, R4.1-R4.6
  - Verification: V3, V5, V9
  - Checks: C1, C2, C3
  - Positive: Shared ranking/filter intersection and other-entity matching are deterministic; watcher/manual refresh share revisions and stale-data rules.
  - Negative: Reordered requests cannot replace current data; failed/deleted reload is not current-empty; unchanged bytes keep revision and removed selection clears.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: User approved engine-only shared search, revision/observation-bound acceptance and common manual/change-notification refresh. Failed collections retain stale data/hash provenance; that original wave did not wire the watcher runtime. Evidence: evals/task-3.2.md; see the subsequent continuation below. Full task 3.1/native dependencies and full task completion remain pending.
  - Owned-watcher continuation: Owned notification/retry lifecycle, reliable dirty/rescan overflow and source-bound automatic refresh pass targeted and full local regression checks. Evidence: evals/task-3.2-watcher.md. Notify internal backend-thread exit, other hosts and native/full task completion remain unverified.

- [ ] 3.3 Expose real dependency and integrity findings
  - Depends: 3.1
  - Paths: tools/vfa-engine/src/federation/dep_graph.rs; tools/vfa-engine/src/federation/integrity.rs; tools/vfa-engine/src/engine/findings.rs; tools/vfa-engine/tests/relationship_integrity.rs
  - Design: D2, D9, D10, D11
  - Requirements: R5.1-R5.5, R11.1
  - Verification: V4
  - Checks: C1, C3
  - Positive: Existing graph/hash algorithms return exact edges, cycles, source paths and matched/missing/mismatched findings with provenance. Only the existing `DependencyGraph` and the SHA-256 algorithm are reused; files are read and hashed through separate bounded reads, not through the legacy integrity verifier (`federation::integrity`). The legacy integrity verifier preserves existing behavior except for explicitly approved R11.3 filesystem safety and fail-closed compatibility changes documented in evals/task-1.6.md.
  - Negative: Missing/invalid manifest is unavailable, unresolved references remain findings and inspected content is never executed or opened automatically.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: User approved snapshot-bound graph/hash findings and confined bounded Unix file observations. Non-Unix safe file backend, aggregate digests and native/full dependencies remain unverified. Evidence: evals/task-3.3.md. No inspected content execution or full-task completion is implied.
  - Note (2026-12-10, amended 2026-12-11): the Positive above is not met. Task 1.6's special-file continuation (`49bb9d2c`) and integrity follow-up changed the legacy verifier's path and error handling: on Unix a listed FIFO or device that opens, or a path whose open still returns `WouldBlock` when its retries end (such as a file that a lease still holds off), now fails. Owner decision (2026-12-11): the owner approved those enumerated R11.3 changes (PR #255 decision-table rows 4 and 26) and amended only the Positive's legacy-verifier sentence to the wording above; the task's other criteria are unchanged and the task stays unchecked. Evidence: evals/task-1.6.md.

- [ ] 3.4 Populate governance results with honest input quality
  - Depends: 1.3, 3.1, 3.2, 3.3
  - Paths: tools/vfa-engine/src/engine/governance.rs; tools/vfa-engine/src/federation/scanner.rs; tools/vfa-engine/src/policy/; tools/vfa-engine/src/headless/reporter.rs; tools/vfa-engine/src/models/report.rs; tools/vfa-engine/tests/governance_contracts.rs; tools/vfa-engine/tests/fixtures/governance/
  - Design: D9, D10, D11
  - Requirements: R6.1-R6.6, R6.8-R6.10, R10.3
  - Verification: V2, V4
  - Checks: C1, C3
  - Positive: Two fixed workspace fixtures yield exact coverage/drift/policy results, suppression semantics and report parity through existing services.
  - Negative: Absent/invalid/unreadable/mixed inputs produce NOT_CONFIGURED, UNAVAILABLE or PARTIAL with denominators/exclusions and stale provenance, not healthy zeros.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Additive structured scan observations, same-observation report quality and retained governance provenance pass local contracts, including reviewed empty-registry and unlistable-root regressions. Evidence: evals/task-3.4.md. Legacy vector/report contracts and full/native dependencies remain unchanged.

- [ ] 4. Profile, evidence and execution safety

- [x] 4.1 Implement private profile paths and exclusive ownership
  - Depends: 1.2
  - Paths: tools/vfa-engine/src/engine/profile.rs; tools/vfa-engine/tests/profile_ownership.rs
  - Design: D8, D11
  - Requirements: R9.8, R10.4-R10.6, R10.10
  - Verification: V7, V11
  - Checks: C2, C3
  - Positive: OS-appropriate private roots or explicit overrides use native identity and an OS owner lock held for the session; test two native processes.
  - Negative: A second instance cannot recover live jobs or write the owned profile; no temporary fallback, PID-file inference or active-lock unlink.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-4.1.md; real Linux process exclusion, normal release and crash recovery pass; other native hosts remain unverified. Existing 17/11 full-suite failures are unchanged.
  - Scope: engine slice; no Desktop or TUI code uses it yet. Its consumers are
    pending in 4.3, 4.6, 5.3, 6.1 and 6.8.


- [x] 4.2 Implement the isolated journal and real commit receipts
  - Depends: 4.1
  - Paths: tools/vfa-engine/src/persistence/operations.rs; tools/vfa-engine/src/persistence/operation_schema.rs; tools/vfa-engine/tests/journal_commits.rs
  - Design: D8, D10
  - Requirements: R10.1-R10.2, R10.4-R10.5, R10.8, R10.11
  - Verification: V7
  - Checks: C2, C3
  - Positive: Distinct schema identity and transactional event/projection updates return a receipt only after successful COMMIT; query actual persisted records.
  - Negative: Injected SQL/commit failures are errors, conflicting duplicate payloads reject, foreign/newer stores stay intact and legacy v4 fixture hashes never change.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-4.2.md; thirteen real journal tests pass per feature mode, including actual commit failure/rollback, store preservation, ownership and projection-consistency regressions. Full failures remain exactly 17/11; native/lifecycle integration remains unverified.
  - Scope: engine slice; no Desktop or TUI code uses it yet. Its consumers are
    pending in 4.3, 4.6, 4.7, 5.3 and 6.8.


- [ ] 4.3 Implement evidence admission, recovery and idempotence
  - Depends: 1.5, 2.6, 4.2
  - Paths: tools/vfa-engine/src/engine/evidence.rs; tools/vfa-engine/src/persistence/operations.rs; tools/vfa-engine/tests/evidence_recovery.rs
  - Design: D3, D8, D10, D11
  - Requirements: R9.2, R9.8, R10.1, R10.5, R10.9-R10.11
  - Verification: V6, V7
  - Checks: C3, C6
  - Positive: Durable start gates action; observed outcome remains separate from audit status; pending evidence for admitted jobs stays bounded, and same-ID evidence retries deduplicate without replay under profile ownership.
  - Negative: Failed start launches nothing; terminal commit failure preserves known success plus audit FAILED; permanent errors never loop or trigger action replay.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Evidence-only admission, bounded retries and exclusive-owner restart recovery pass real temporary-database/process contracts, with narrow journal queries/controller ownership. Evidence: evals/task-4.3.md. Only inert action probes; no schema migration, real helper wiring or full/native dependency completion.
  - Note (2026-12-10): the retry cap these contracts tested
    (`MAX_EVIDENCE_RETRIES = 3`, `retries_are_bounded_and_never_clear_uncommitted_evidence`)
    was removed. One pending evidence event is still the bound; transient retry
    attempts are no longer capped
    (`transient_retries_are_unbounded_and_commit_identical_evidence_after_recovery`).
  - Note (2026-12-25): authorized launches are recorded now. A host with a journal saves the start before the program runs, publishes the outcome, and saves the end after that. If the end cannot be saved, the outcome stays and nothing else is launched. The owner had been asked whether to start this and had not answered when it was built; the owner then merged it (pull request 284, 2026-12-26). It changes files outside Paths: `engine/runtime.rs`, `engine/contracts.rs`, `engine/trust.rs`, `engine/session.rs`, `engine/profile.rs`, `security/redact.rs`, `security/sanitize.rs`, a comment in `engine/operations.rs` and two test files. Nothing in Desktop uses this yet (5.3, 5.4), and Windows and macOS have only headless CI. Evidence: evals/task-4.3.md. Full task unchecked.

- [ ] 4.4 Resolve native helpers and validated launch specifications
  - Depends: 1.2, 2.6
  - Paths: tools/vfa-engine/src/engine/helper_runtime.rs; tools/vfa-engine/tests/helper_runtime.rs
  - Design: D5, D7
  - Requirements: R7.2-R7.3, R12.3, R15.3-R15.5
  - Verification: V6, V11
  - Checks: C2, C3
  - Positive: Resolve installed Node/npm CLI/Python and construct native ProgramSpec with filtered environment; execute real native Windows prerequisite fixtures.
  - Negative: Missing helpers diagnose without installing; spaces/Unicode/drive separators keep identity; injection-like values cannot become shell strings.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 4.5 Bind session trust to execution manifests
  - Depends: 3.1, 4.3, 4.4
  - Paths: tools/vfa-engine/src/engine/execution_manifest.rs; tools/vfa-engine/src/engine/trust.rs; tools/vfa-engine/tests/execution_trust.rs
  - Design: D2, D5, D10
  - Requirements: R7.6, R15.1-R15.3, R15.8-R15.9
  - Verification: V7, V11
  - Checks: C3
  - Positive: Enumerate known code/config/runtime identities without executing checkout code; grants bind current revision and disclosed effects.
  - Negative: Changed code invalidates grants; incomplete inventories require execution-specific trust; no persisted trust or browse-time helper/version probes.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2026-12-25): the owner kept the first alpha on Windows, macOS and Linux and authorized this task. The manifest and the session trust ledger are built and tested on Linux x86_64. No caller uses them yet (5.3, 5.4), a package script is always incomplete and so needs a new decision for every run, and Windows and macOS have only headless CI. Evidence: evals/task-4.5.md. Full task unchecked.

- [ ] 4.6 Implement confirmed local registry and report-file writes
  - Depends: 1.3, 1.5, 4.1, 4.3
  - Paths: tools/vfa-engine/src/engine/local_writes.rs; tools/vfa-engine/tests/local_writes.rs
  - Design: D8, D9, D10, D11
  - Requirements: R6.7, R10.1, R10.3, R10.5-R10.7, R10.10
  - Verification: V2, V7, V11
  - Checks: C3
  - Positive: Existing services supply registry/report content; confirmation binds path/change/overwrite; profile preferences and writes retain operation evidence.
  - Negative: Dismissed/stale confirmations or missing audit receipt produce zero target writes; preserve existing files and clean only owned uncommitted temporaries.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 4.7 Integrate cancellation and shutdown of real blocking workers
  - Depends: 1.5, 2.6, 3.4, 4.2, 4.3
  - Paths: tools/vfa-engine/src/engine/runtime.rs; tools/vfa-engine/src/engine/contracts.rs; tools/vfa-engine/src/headless/reporter.rs; tools/vfa-engine/tests/worker_shutdown.rs; tools/vfa-desktop/tests/bridge.rs; tools/vfa-desktop/tests/native_smoke.rs
  - Design: D3, D8, D10, D11, D12
  - Requirements: R9.2, R9.4, R9.7-R9.9, R10.9-R10.11
  - Verification: V6, V7, V8
  - Checks: C3, C4, C5, C6
  - Positive: Actual scans cooperate with cancellation; controlled SQLite busy/interruption, writer drain and foreground shutdown acknowledgment finish with observed worker exit and preserved evidence.
  - Negative: Dropping a future, returning from shutdown_timeout or passing subprocess-only admission cannot prove blocking workers stopped; no premature terminal/shutdown success under pressure.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Path reconciliation (owner ruling 2026-12-20, PR #271 decision 3): `contracts.rs` (the cancelled-while-running completion) and `headless/reporter.rs` (cooperative scan checks, reusing the existing report generation) join the Paths. Requirements, dependencies and acceptance criteria are unchanged. Evidence: evals/task-4.7-windows.md.

- [ ] 5. Authoritative export and gate integration

- [x] 5.1 Build one authoritative final-artifact export planner
  - Depends: none
  - Paths: scripts/export-marketplace-agents.mjs; tests/export-plan.test.mjs
  - Design: D6
  - Requirements: R8.1-R8.3, R11.5
  - Verification: V5
  - Checks: C7
  - Positive: One Node planner/renderer serves legacy and plan-json modes with identities, collisions, companions, transforms and final-content digests.
  - Negative: Preview creates no target file/directory/lock; unknown effects fail; Codex destination-dependent bytes and existing export modes match fixed expectations.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Evidence: evals/task-5.1.md; actual canonical plans, no-write preview, fixed legacy bytes/modes, hard-link refusal and all seventeen C7 CLI tests pass (an aggregate process tally: the opt-in Codex marketplace E2E file exits zero with SKIP unless `RUN_CODEX_PLUGIN_MARKETPLACE_E2E=1`, and no log shows it ran, so that E2E is UNVERIFIED; see evals/task-5.1.md); no apply-mode/native proof claimed.


- [ ] 5.2 Implement verified apply and reliable protocol outcomes
  - Depends: 2.4, 2.5, 2.6, 4.3, 5.1
  - Paths: scripts/export-marketplace-agents.mjs; tools/vfa-engine/src/engine/export_protocol.rs; tests/export-apply.test.mjs; tools/vfa-engine/tests/export_protocol.rs
  - Design: D6, D7, D8
  - Requirements: R8.5, R8.7, R8.9-R8.10, R9.5-R9.6, R15.5
  - Verification: V5, V6, V7
  - Checks: C3, C6, C7
  - Positive: Revalidate whole plan then writes; derive final bytes once and parse bounded ordered outcomes before lossy/redacted projections.
  - Negative: Changed identities, malformed/oversized frames, missing summary and evidence failure stop writes with retained effects plus uncertainty; zero-exit truncation cannot pass.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Node-only verified apply/protocol producer may proceed after 5.1; Rust parser/redaction, lifecycle/journal integration and full task dependencies remain pending.
  - Preparation evidence: evals/task-5.2.md; strict Node apply/ordered producer, real failure/pipe/limit tests and root validation pass; Rust consumer/journal/native and full task remain pending.
  - New installation-free consumer slice: The current executable-task request admits an isolated Rust byte-framing/expected-plan validator after 5.1. Evidence: evals/task-5.2-consumer.md. Shared output-budget/redaction, process stop/drain, operation authorization, journal and native dependencies remain pending; the full task stays unchecked.

- [ ] 5.3 Wire single-use preview authorization to execution
  - Depends: 1.5, 3.1, 3.2, 4.3, 4.4, 4.5, 5.2
  - Paths: tools/vfa-engine/src/engine/export.rs; tools/vfa-engine/tests/export_authorization.rs
  - Design: D2, D3, D5, D6, D8, D10
  - Requirements: R4.6, R8.1-R8.10, R9.1-R9.2, R10.1, R10.5
  - Verification: V3, V5, V7, V11
  - Checks: C3, C7
  - Positive: Trusted/audited preview yields a current single-use permit; confirmation rechecks freshness/identities and durably records one apply authorization.
  - Negative: Duplicate/dismissed/stale inputs or failed audit yield zero apply calls; cancellation/timeouts preserve partial/unknown effects without replay or rollback.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 5.4 Integrate trusted authoritative gate execution
  - Depends: 1.5, 2.6, 3.1, 4.3, 4.4, 4.5
  - Paths: tools/vfa-engine/src/engine/validation.rs; tools/vfa-engine/tests/trusted_validation.rs
  - Design: D3, D5, D7, D8
  - Requirements: R7.1-R7.6, R9.1-R9.3, R10.5, R15.8-R15.9
  - Verification: V6, V7, V11
  - Checks: C1, C3
  - Positive: Existing gate definitions/dependencies and full npm validate pipeline keep their exact semantics; Run follows trust and durable authorization.
  - Negative: Missing runtime/gate, stale manifest or failed audit starts nothing; failed dependencies cannot yield aggregate success; retain actual exit/cleanup evidence.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2026-12-26): the owner chose to build this and then 6.6. The engine can now plan a gate run from the existing definitions and start each step only after its own review and approval, with the start and the end recorded; a failed, stopped, timed-out or lost step is never a success and nothing after it starts. A gate that is not exactly `npm run <script>` is refused by name, because trust covers package scripts only. It also adds three read-only questions to `engine/runtime.rs` and a note of whether a request's start was saved, outside Paths. No screen calls this yet (6.6), Desktop still starts without a journal, and Windows and macOS have only headless CI. Evidence: evals/task-5.4.md. Full task unchecked.

- [ ] 6. Native desktop workflows

- [ ] 6.1 Build the native shell and explicit checkout picker
  - Depends: 1.4, 1.5, 2.6, 3.1, 4.1, 4.7
  - Paths: tools/vfa-desktop/src/app.rs; tools/vfa-desktop/src/checkout_picker.rs; tools/vfa-desktop/tests/ui/context.rs; parent-approved Desktop-local product/surface context artifacts if absent
  - Design: D2, D3, D4
  - Requirements: R1.1-R1.6, R12.4, R15.1, R15.7
  - Verification: V3, V8, V11
  - Checks: C4, C5
  - Positive: Resolve Impeccable context/visual direction and craft-floor prerequisites before UI edits without inventing facts; canonical context, saved-source validation and unavailable/picker state work with keyboard and pointer through the real bridge.
  - Negative: No implicit source/trust grant, telemetry, download, helper/network/target write, credential prompt or cloud action at launch/browse; obsolete results cannot repopulate a switched context.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Windows scoped preparation (2026-12-20): the owner approved the visual direction (`tools/vfa-desktop/design/product-context.md`; `tools/vfa-desktop/PRODUCT.md`). The shell, the context bar and the explicit picker run over the engine's `SourceSession`, with loads on GPUI's background executor, one at a time. Nine headless `ui` tests and three mutants pass, and `native_smoke --scenario shell --backend windows` passes 3 of 3 natively. Saved-source persistence, native keyboard, pointer and AT, 200% scale, macOS and native Linux remain unverified. Evidence: evals/task-6.1-windows.md. Full task unchecked.

- [ ] 6.2 Build catalog lists and complete entity details
  - Depends: 3.1, 6.1
  - Paths: tools/vfa-desktop/src/catalog/mod.rs; tools/vfa-desktop/src/catalog/details.rs; tools/vfa-desktop/tests/ui/catalog.rs
  - Design: D2, D4, D10
  - Requirements: R2.1-R2.6, R15.6
  - Verification: V3, V8, V11
  - Checks: C4
  - Positive: All six collections and their relationships/metadata use reusable native controls with stable IDs and dynamic counts/options.
  - Negative: Missing optional fields and failed/empty collections stay distinct; external content/links are inert and no fabricated metadata appears.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Windows scoped preparation (2026-12-20): six collection views, an entity list and a details panel over the engine's `CatalogSnapshot` and `CatalogStore`. The list uses GPUI's listbox pattern and shows stable ID order. Absent, empty and missing relations stay distinct, and a relation into a failed file reads unavailable. Catalog text is inert, with control and bidirectional characters shown as visible codes. An independent review's nine confirmed findings are fixed. Twelve headless `ui` tests kill ten mutants, and `native_smoke --scenario shell --backend windows` passes 3 of 3 with this code. Native keyboard, pointer and AT, 200% scale, the `STALE` path (needs 6.3), macOS and native Linux remain unverified. Evidence: evals/task-6.2-windows.md. Full task unchecked.

- [ ] 6.3 Wire query filters, stable selection and freshness
  - Depends: 3.2, 6.2
  - Paths: tools/vfa-desktop/src/catalog/search.rs; tools/vfa-desktop/src/catalog/filters.rs; tools/vfa-desktop/src/catalog/freshness.rs; tools/vfa-desktop/tests/ui/search.rs
  - Design: D2, D3, D4, D10
  - Requirements: R3.1-R3.7, R4.1-R4.6
  - Verification: V3, V5, V8, V9
  - Checks: C3, C4
  - Positive: Actual controls drive shared intersection/ranking, Unicode, no-match editing and honest reload state with stable entity selection.
  - Negative: Out-of-order results cannot overwrite current state; deleted selection clears and failed refresh never becomes current-empty or confirms a stale preview.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Windows scoped preparation (2026-12-20): a search field, provider and harness selects and a manual Refresh drive the engine's `CatalogController` and `SourceSession::refresh`. Results are the engine's own matching and ranking; older results are rejected; selection follows the engine and clears when its entity leaves the result. A failed refresh keeps the last data as `STALE` with every problem named; the freshness line shows the revision and UTC observation time. The R4.6 confirmation gate is unit-tested, with no Preview yet. One engine addition: `CatalogController::clear_selection`. Two review workflows' confirmed findings are fixed. Headless `ui` tests (20 for 6.3) kill 17 of 21 mutants; the four survivors are recorded as untested branches. `native_smoke --scenario shell --backend windows` passes 4 of 4 with this code. Since then `native_smoke --scenario catalog --backend windows` passes 3 of 3: queries, key-driven provider and harness choices, keystrokes interleaved with refreshes, and changed and failed refreshes in a real window, judged against an independent engine session (GPUI-level input, not OS input). Watcher auto-refresh, agents-only filter choices (engine gap), OS-level keyboard and pointer input, AT, 200% scale, macOS and native Linux remain unverified. Evidence: evals/task-6.3-windows.md. Full task unchecked.
  - Note (2026-12-22): "Watcher auto-refresh" in the entry above is now partial on Windows. Automatic refresh was wired through the engine host on 2026-12-21, and `native_smoke --scenario catalog_watch` passed on the reference host. Its timing is one sample, not measured against R14, and a notify-burst engine test is flaky. The other items listed there remain unverified. Evidence: evals/task-6.3-windows.md, "Automatic refresh". Full task unchecked.
  - Note (2026-12-22, later): two points of the note above are superseded. The burst test was not a random flake: its fixed bound was a wall-clock assumption, and the replacement tests drop it and assert only a burst already queued or delivered; whether a burst in flight should have a bound is left to the owner. The timing is 21 samples (516 to 538 ms, mostly the 500 ms debounce), still not an R14 measurement. Evidence: evals/task-6.3-windows.md, "Windows follow-ups (2026-12-22)". Full task unchecked.

- [ ] 6.4 Build relationships and integrity evidence views
  - Depends: 3.3, 6.2
  - Paths: tools/vfa-desktop/src/relationships.rs; tools/vfa-desktop/src/integrity.rs; tools/vfa-desktop/tests/ui/findings.rs
  - Design: D4, D9, D11
  - Requirements: R5.1-R5.5
  - Verification: V4, V8
  - Checks: C3, C4
  - Positive: Selectable native findings show real edges, paths, hashes and provenance from engine fixtures.
  - Negative: Cycle/missing-reference/manifest failures remain visible rather than green status; selection never automatically opens or executes content.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 6.5 Build populated governance and registry workflows
  - Depends: 3.4, 4.6, 6.1
  - Paths: tools/vfa-desktop/src/governance/; tools/vfa-desktop/tests/ui/governance.rs
  - Design: D4, D8, D9, D10, D11
  - Requirements: R6.1-R6.10
  - Verification: V4, V7, V8
  - Checks: C3, C4
  - Positive: Real workspace coverage/drift/policy views include scopes/severity/provenance and explicit confirmed registration/removal.
  - Negative: Absent/invalid/mixed/stale inputs cannot look like complete healthy zeros; unconfirmed registry actions perform no mutation.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 6.6 Build validation jobs and honest output controls
  - Depends: 5.4, 6.1
  - Paths: tools/vfa-desktop/src/jobs/; tools/vfa-desktop/tests/ui/jobs.rs
  - Design: D3, D4, D5, D7, D8, D10, D11
  - Requirements: R7.1-R7.6, R9.1-R9.9
  - Verification: V6, V7, V8, V11
  - Checks: C3, C4, C6
  - Positive: Run/cancel, redacted bounded tail and actual lifecycle/exit/evidence states work from pointer and keyboard.
  - Negative: Missing helpers, failed dependencies, output loss and incomplete cleanup cannot be painted as success or complete output.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2027-01-01): built ahead of the unchecked dependency 6.1, on the owner's choice of 2026-12-26. The Desktop now opens its private profile and journal when it starts (`--profile <directory>` names another one; without a journal it browses only and says why), and a Validation surface plans a gate run, shows the engine's trust question, starts each step only on its own Run, shows the engine's status, exit code, cleanup and output-loss facts and a bounded redacted tail, cancels, and asks wait-or-cancel when the window is closed during a step. Headless tests with real `npm` runs on Linux; Windows and macOS have compile and headless CI only, and the changed native smoke expectations are unverified. Outside Paths: `src/engine_start.rs`, `src/app.rs`, `src/lib.rs`, `src/main.rs`, two small additions in `tools/vfa-engine`. Evidence and limits: evals/task-6.6.md. Full task unchecked.

- [ ] 6.7 Build preview-bound export workflow
  - Depends: 5.3, 6.1
  - Paths: tools/vfa-desktop/src/export/; tools/vfa-desktop/tests/ui/export.rs
  - Design: D4, D5, D6, D7, D8, D10, D11
  - Requirements: R8.1-R8.10
  - Verification: V5, V6, V7, V8
  - Checks: C3, C4, C7
  - Positive: Wizard presents authoritative source/destination/selection/conflicts/effects and consumes one explicit confirmation for an unchanged preview.
  - Negative: Cancel makes no target writes; double-click/stale inputs cannot reauthorize; partial effects and uncertainty survive failures without retry/rollback.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 6.8 Build persisted audit and report views
  - Depends: 1.3, 4.2, 4.3, 4.6, 6.1
  - Paths: tools/vfa-desktop/src/reports/; tools/vfa-desktop/tests/ui/reports.rs
  - Design: D4, D8, D9, D10, D11
  - Requirements: R10.1-R10.11
  - Verification: V2, V4, V7, V8
  - Checks: C3, C4
  - Positive: Audit queries actual records, durability stays independent of execution, and report/file-export quality and overwrite confirmation remain explicit.
  - Negative: A locked/corrupt/failed store is not an empty log or durable success; no legacy schema reset/import/deletion occurs.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 6.9 Complete common theme, keyboard and focus semantics
  - Depends: 6.1, 6.2, 6.3, 6.4, 6.5, 6.6, 6.7, 6.8
  - Paths: tools/vfa-desktop/src/ui/; tools/vfa-desktop/tests/ui/common_accessibility.rs
  - Design: D4, D11, D12
  - Requirements: R13.1-R13.9
  - Verification: V8
  - Checks: C4
  - Positive: All required flows have real keyboard actions, accessible names/state, modal restoration, OS/override theme and reachable scaled controls.
  - Negative: Disconnected callbacks despite matching labels fail; focus traps, color-only errors and clipped 200-percent controls fail. Native AT proof remains separate.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2026-12-22): Windows groundwork only, on the shell of 6.1 to 6.3. Headless tests (`tests/ui/theme.rs`) show the same elements, states and bounds in Dark as in Light and measure token contrast; three of the 11 listed pairs are below their WCAG bound in Light, and a fourth pair outside the test (the focus ring of a selected tab) is derived at about 1.70:1 in Light; all four await an owner decision. `native_smoke --scenario appearance` draws the shell in both modes in GPUI's own frame. The application's own OS sync, an operator override and surfaces 6.4 to 6.8 are not covered. Evidence: evals/task-6.3-windows.md, "Windows follow-ups (2026-12-22)". Full task unchecked.
  - Note (2026-12-22, second round): `vfa_desktop::init` (`src/lib.rs`) now holds the startup sync and subscribes to each window's appearance, so by the pinned sources the theme should follow a live OS change, which it did not do before (derived from code, not observed). Tested in process (two headless tests and the `appearance` scenario); a live OS change, an OS set to Light and an operator override are not observed or built. `native_smoke --scenario reflow` judges the 200% geometry and doubled text in real windows at 150% with real font metrics. Its image shows one open defect that no check judges: at doubled text the sidebar name is wider than the 168 px sidebar and is drawn across its border. Not R13.6 or R13.8 acceptance; this task stays open. Record: evals/task-6.3-windows.md, "Windows follow-ups, second round (2026-12-22)".
  - Note (2026-12-22, third round): at doubled text the sidebar's product name ran over the main area in a real window; it is now cut with an ellipsis inside the sidebar, and `native_smoke --scenario reflow` checks its box, the drawn frame right of the sidebar's edge and, at the default size, the box against the shaped name (Windows, 150%). Truncation is a default; what the sidebar shows at doubled text is an owner design decision. The `a11y` reader now records whether the window is the OS foreground window; the focus check is unchanged in strictness and the cause of its earlier failures is still not established. See evals/task-6.3-windows.md, "Windows follow-ups, third round (2026-12-22)". R13.6 and R13.7 stay UNVERIFIED natively.
  - Note (2026-12-22, fourth round, owner decisions): at doubled text the sidebar name now wraps below the mark onto two lines and is not cut; `native_smoke --scenario reflow` checks each word's box, the stacking and the mark's pixels, and a headless test checks the stacking (Windows, 150%, the default and the doubled text size only). The four Light colour pairs below their WCAG bound are fixed in `vfa_desktop::init` (4.63:1, 4.74:1, 3.76:1 and 3.20:1 by colour arithmetic), and the contrast test lists 13 pairs with no exception. Open: Kit's half-opacity focus band, the only focus indicator of the two buttons without a border, is below 3:1 in both modes. The owner confirmed the reader's foreground comparison; the `a11y` focus failure recurred ten times in a row, each with the foreground answer no. See evals/task-6.3-windows.md, "Owner decisions and fourth round (2026-12-22)". R13.6, R13.7 and R13.8 stay UNVERIFIED natively; this task stays open.
  - Note (2026-12-22, fifth round, owner decision): the two buttons without a visible border now carry a border that takes the ring colour on focus, so Kit's half-opacity band is no longer their only focus indicator. The contrast test lists 14 pairs, and `native_smoke --scenario screenshots` reads the ring colour on both focused buttons in the drawn frame (Light, 150%; thickness not judged). See evals/task-6.3-windows.md, "The owner chose the second fix". R13.6, R13.7 and R13.8 stay UNVERIFIED natively; this task stays open.

- [ ] 7. Complete native acceptance

- [ ] 7.1 Implement and run complete native workflow scenarios
  - Depends: 2.6, 6.9
  - Paths: tools/vfa-desktop/tests/native_smoke.rs; tools/vfa-desktop/tests/native_smoke/
  - Design: D4, D12, D13
  - Requirements: R12.1-R12.6, R13.1-R13.9, R16.8-R16.9
  - Verification: V8, V10
  - Checks: C5, C8
  - Positive: Scenario driver runs built application workflows on all four native backend configurations with actual window/interaction evidence.
  - Negative: Wrong backend, missing native host or headless-only/compile-only artifacts cannot pass; packaged rerun is a distinct dependent check in 8.1.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2026-12-22): Windows groundwork only. `native_smoke --scenario app_launch --backend windows` starts the built `vfa-desktop.exe` (debug profile, started by Cargo, not a package) and judges its empty start through a read-only UI Automation reading and its icon images; it sends no input, loads no checkout and ends with a kill. No workflow is run through the built application, and no other backend is covered. This task stays open. Record: evals/task-6.3-windows.md, "Windows follow-ups, second round (2026-12-22)".

- [ ] 7.2 Implement native AT, IME and clipboard evidence capture
  - Depends: 6.9, 7.1
  - Paths: tools/vfa-desktop/tests/native_accessibility.rs; tools/vfa-desktop/tests/native_accessibility/
  - Design: D4, D12
  - Requirements: R13.1-R13.9
  - Verification: V8
  - Checks: C8
  - Positive: Harness records platform/AT versions and supports reproducible real keyboard, announcements, composition, clipboard and scaling observations.
  - Negative: Missing human/AT observations, synthetic tree-only records or wrong-target evidence are UNVERIFIED and cannot complete acceptance.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 7.3 Implement the fixed performance corpus and measurement harness
  - Depends: 6.3, 6.6, 6.9
  - Paths: tools/vfa-desktop/tests/performance.rs; tools/vfa-desktop/tests/fixtures/performance/
  - Design: D2, D3, D7, D12
  - Requirements: R14.1-R14.6
  - Verification: V6, V8, V9
  - Checks: C9
  - Positive: Exact 10000-entity corpus, query mix/pacing, warmup, simultaneous pressure, raw samples and nearest-rank budgets are measured per reference target.
  - Negative: Empty/changed fixtures, missing overlap, excluded slow samples or another platforms results cannot pass; no unmeasured performance claim.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Note (2026-12-22): scoped Windows preparation only, ahead of the dependencies 6.6 and 6.9. `tests/performance.rs` generates the 10,000-entity corpus, checks it against committed hashes and measures startup (R14.2, to a populated frame that is not proven interactive) and search (R14.3) on Windows x64 with raw samples and a nearest-rank p95. Not done: simultaneous pressure and navigation (R14.5), cancellation under this harness (R14.4), the other targets, and an approved reference machine. The fixture is generated, not committed; the timed child is the harness, not the shipped binary; the target is not compiled in CI. A measurement on one host, not acceptance; this task stays open. Record: evals/task-6.3-windows.md, "Performance harness".
  - Note (2026-12-22, fifth round, owner decisions): the owner approved this host as the Windows reference machine, the pace counted from first input events, and the generated fixture with committed hashes as "version and commit the fixture", and authorized a CI lint of the target: CI now lints it by name on Linux and, for its Windows-only code, on Windows, and never runs it. This supersedes "an approved reference machine" and "the target is not compiled in CI" above. The approvals do not make R14.2 or R14.3 verified: the startup clock stops at a populated frame that is not shown to take input, and the timed child is the harness, not the shipped binary. A rerun at `92637712` on a clean tree passed twice (startup p95 869.9 ms and 775.1 ms; search p95 133.6 ms and 136.6 ms): a measurement, not acceptance. See evals/task-6.3-windows.md, "Owner decisions, second set, and fifth round (2026-12-22)". This task stays open.

- [ ] 7.4 Audit native visual quality with Impeccable
  - Depends: 7.1, 7.2, 7.3
  - Paths: Read-only resolved Desktop source/tokens and native workflow evidence; write only the task-scoped audit report in the explicitly selected evidence bundle
  - Method: impeccable critique + audit
  - Design: D4, D11, D12
  - Requirements: R13.1-R13.9, R16.7-R16.9
  - Verification: V8, V9, V10, V12
  - Checks: C8, C9, C13
  - Positive: One batched native inspection produces scene-linked prioritized findings across the C13 matrix; paths are discovered and relocation/Unicode fixtures work; desktop-specific evidence and mobile-only exclusions are explicit.
  - Negative: Mock/web-only or stale/wrong-backend captures, invented desktop support, fixed install/output paths or score-only findings fail; audit makes no UI edits and does not waive AT/performance proof.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 7.5 Refine the audited UI with Impeccable and confirm once
  - Depends: 7.4
  - Paths: Only resolved Desktop UI source/tests in the parent-approved audit remediation set; task-scoped confirmation report in the selected evidence bundle
  - Method: impeccable polish
  - Design: D4, D11, D12
  - Requirements: R13.1-R13.9, R14.6, R16.7-R16.9
  - Verification: V8, V9, V10, V12
  - Checks: C4, C8, C9, C13
  - Positive: One scoped fix batch preserves the established identity and safety behavior; at most one native confirmation round binds before/after findings and C4/C8/C9 results to the final build; lesser deferrals have rationale/owner.
  - Negative: Unresolved P0/P1, stale AT/performance results, out-of-scope redesign/copy/behavior changes, unportable paths or repeated polishing cannot pass; stop and replan rather than mark unfinished work complete.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 8. Delivery and final readiness

- [ ] 8.1 Implement verified per-target packaging and notices
  - Depends: 1.4, 7.1
  - Paths: tools/vfa-desktop/packaging/; scripts/check-vfa-desktop-package.py; tools/vfa-desktop/tests/packaging/
  - Design: D1, D12, D13
  - Requirements: R12.1-R12.6, R16.1-R16.5, R16.8-R16.9
  - Verification: V1, V8, V10
  - Checks: C1, C2, C10
  - Positive: Packages carry actual assets/notices/checksums; clean-target unpacked apps rerun workflows from unrelated CWD with selected checkout and explicit helper prerequisites.
  - Negative: Missing runtime/asset/license, undeclared unsigned status, developer-CWD dependency or security bypass instructions fail; no dirty/no-verify publication-gate bypass.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

- [ ] 8.2 Wire cross-consumer local CI and supply-chain gates
  - Depends: 1.2, 1.4
  - Paths: .github/workflows/vfa-tui-ci.yml; .github/workflows/gpui-desktop-ci.yml; .github/workflows/native-runner-probe.yml; tools/vfa-desktop/deny.toml; tests/gpui-ci-contracts.test.mjs; tools/vfa-desktop/tests/native_smoke.rs (probe harness change only)
  - Design: D1, D12, D13
  - Requirements: R11.1-R11.6, R12.1-R12.6, R16.1-R16.2, R16.6, R16.8-R16.9
  - Verification: V1, V2, V8, V10, V12
  - Checks: C1, C2, C4, C11
  - Positive: Path-filter fixtures require shared-engine/exporter changes to exercise both graphs and native gates; validate target/source/license policy without weakening TUI policy.
  - Negative: Filtered-out required consumer, green skipped jobs, incompatible toolkit snapshots or altered authoritative validation semantics fail; no external run/push/upload without approval.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.
  - Installation-free preparation: Guard actual TUI/Desktop path filters and add explicitly static-only Desktop checks using existing tools. No install/setup steps, native acceptance claim, new runner labels or license-policy fiction. Full native jobs, supply-chain policy and both-graph execution remain deferred.
  - Preparation evidence: evals/task-8.2.md; the static-contracts job and local mutation checks, not native or supply-chain acceptance. Full task unchecked.
  - CI runtime optimization (2026-12-11, owner-authorized under R16.6): the repository validation workflow partitions only the exhaustive negative exporter CLI matrix into four disjoint shards; the original required `CI / validate` check succeeds only when every worker succeeds. The ordinary local/Desktop `npm run validate` command retains its full ordered semantics with no shard variable. TUI search property cases share one immutable catalog snapshot but keep their independent engines, assertions and case counts. TUI workflow commands, security policy and native acceptance status are unchanged. CI at `f071cb89` passed: 3,636 negative cases across four 909-case shards, main validation 344s (baseline 621s), Rust property binary 40.45s (baseline 257.44s); all 173 tests in that binary passed. Task remains unchecked.
  - DRY follow-up (2026-12-11, owner-authorized under R16.6): all four negative shards now run independently of the main ordered validator, with a fail-closed aggregate. Three pairs of CLI assertion groups share exact argv results only after independent case sets agree; local default coverage remains exhaustive. Search property oracles reuse their own query pattern, matcher and buffer and compare reuse against fresh instances. Dependency download caching and obsolete PR cancellation do not bypass tests. Desktop/native workflow and TUI gate remain unchanged. New timing/coverage evidence pending; task remains unchecked.
  - TUI-only fixture repair (2026-12-11): CI at `22cdaa3d` failed in legacy `cancel_terminates_process_group_descendants` when the parent observed an empty PID file before its writer completed. Publish the PID atomically and bound acknowledgment waiting; missing or invalid PID still fails after attempting group cleanup. The original termination assertion, production executor and Desktop test graph remain unchanged. Owner direction: retain separate TUI and Desktop Rust toolchains, lockfiles, CI gates and release paths; shared engine contracts remain separately executed under each graph. Full CI verification pending.
  - Compile-gate continuation (2026-12-10, owner-authorized under R16.6): `gpui-desktop-ci.yml` adds a `linux-x64-compile` job that installs the toolchain pinned in `rust-toolchain.toml` and runs fmt, clippy (`native_smoke` by name: linted, never run) and the ordinary headless tests with the committed lockfile, then cargo-deny with `tools/vfa-desktop/deny.toml` (TUI policy mirrored, zero advisory exceptions). It also triggers on `tools/vfa-tui/**`, so the shared engine cases run under both lock graphs. It launches no native window and is labeled not native acceptance. The same commands pass locally at lock `ec550290` and in the job's first CI run, at `49671f8a`. Evidence: evals/task-8.2.md. Native jobs, other targets and supply-chain acceptance remain; full task unchecked.
  - Native runner probe (planned 2026-12-13, owner-directed; corrected 2026-12-13; authorized under R16.6 and built 2026-12-18 in `.github/workflows/native-runner-probe.yml`): add a non-blocking CI job that runs `cargo +1.99.1 test --manifest-path tools/vfa-desktop/Cargo.toml --locked --test native_smoke -- --scenario bootstrap --backend <macos|windows> --evidence-dir <dir>` directly on the GitHub-hosted `macos-15` arm64 and `windows-2025` runners, with no Docker. It goes in `cross-platform-ci.yml` or a new workflow, not `gpui-desktop-ci.yml`, whose jobs and steps `tests/gpui-ci-contracts.test.mjs` pins and where it bans `continue-on-error`; the chosen file joins this task's Paths when the job is built. Runner image identity (`ImageOS`, `ImageVersion`, actions/runner-images manifest link) goes in a sidecar file the workflow writes beside the evidence, so `native_smoke.rs` and its evidence schema stay unchanged. Every result is labeled probe, not native acceptance (R12.5): whether these runners open a window is unknown until the probe runs; macOS evidence records `gpu` as `null`, and on Windows a pass counts toward GPU rendering only if `gpu.software_render` is false (WARP, "Microsoft Basic Render Driver", is software even when `software_emulated` is false). Windows Server 2025 stands in for the Windows 10+ target only if the owner accepts it. The owner chose (2026-12-18) to add the expected-to-fail, non-blocking Windows-container feasibility job (`microsoft/windows`, pinned by digest, Hyper-V isolation, no network), which records why it fails. Docker-OSX gets no CI job: it cannot run on `macos-15`, breaches the macOS licence (§2J) on any non-Apple-branded host, and provides neither `aarch64-apple-darwin` nor Metal. The local Docker-OSX sandbox README documents a Docker Desktop WSL host, which is not Apple-branded; keeping, caveating or retiring it is an owner decision. Building the job changes the statements that CI never runs `native_smoke` (CLAUDE.md, the header comments of `gpui-desktop-ci.yml`, `cross-platform-ci.yml` and `vfa-tui-ci.yml`, and `tools/vfa-desktop/README.md`), so the same change updates them and refreshes asset integrity last. The owner authorized the macOS and Windows native probes and the container job under R16.6 on 2026-12-18; results are recorded in evals/task-8.2.md as probe evidence. First run (2026-12-18, run 50278906801): macOS FAIL with a null observation, as predicted; Windows PASS on the WARP software adapter, so it does not count toward GPU rendering; container FAIL with `STATUS_DLL_NOT_FOUND`. Harness change (owner-approved 2026-12-18, eval section "Harness change"): the macOS child writes its observation before `cx.quit()` and records `quit_requested`, and `gpu.software_render` marks WARP as software. Re-run (run 50285297238): macOS PASS (`quit_requested` true, 6 painted quads); Windows PASS on WARP (software render, does not count toward GPU rendering); container job failed to run the binary (exit_code -1073741515, 0xC0000135), no observation written; probe results, not native acceptance. Container debug (2026-12-18, owner-directed): the container job now runs `mcr.microsoft.com/windows/server:ltsc2025` by digest with process isolation, records the binary's imports and which of them the image lacks, stages only missing VC++ runtime DLLs app-local, copies the `gpui-pre-windows` HLSL source to the path a debug build compiles it from, and disables DirectComposition; criteria and results in evals/task-8.2.md, "Container debug". Container result (run 50291319541): the image lacked only `vcruntime140.dll`, the cause of 0xC0000135; with it staged the binary loaded and the shaders staged, then `native_smoke` failed with "cannot open windows while headless", as predicted, because a container has no interactive window station; a full Windows VM with a desktop session is the next option. Local Windows native run (2026-12-18, eval section of that name): on a Windows 11 build 26300 laptop the bootstrap passed twice (pass^2) on the NVIDIA GeForce RTX 5080 Laptop GPU with `gpu.software_render` false and 6 painted quads; local native probe evidence, not native acceptance. Owner decision (2026-12-18; reply and its reading quoted in evals/task-8.2.md, "Owner decision"): that Windows 11 host is the Windows reference host, so under R12.5 the run is native runtime verification of the bootstrap scope (not R12.1 alpha acceptance); the remaining Windows obligations are inventoried in evals/windows-unverified.md. Sourced findings: research.md, "Native acceptance host evaluation". Full task unchecked.

- [ ] 8.3 Implement final evidence readiness and regression closure
  - Depends: 7.1, 7.2, 7.3, 7.5, 8.1, 8.2
  - Paths: scripts/verify-gpui-desktop-readiness.py; tests/gpui-readiness/; .kiro/specs/gpui-desktop/evidence/; actually affected generated integrity artifacts
  - Design: D11, D12, D13
  - Requirements: R11.6, R12.5, R14.6, R16.3-R16.9
  - Verification: V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12
  - Checks: C1, C2, C4, C6, C7, C8, C9, C10, C11, C12, C13
  - Positive: Verifier binds every accepted criterion to underlying passing tests/native artifacts and exact source/lock identity; parent audits assertions, updates completion evidence and runs settled-tree gates.
  - Negative: Missing/stale/mismatched evidence, unsupported self-attested PASS-only records and passed skips fail; missing human observations, unresolved visual P0/P1 or stale post-refinement gates block acceptance, while valid attributed native observations are accepted.
  - Estimate: 2-4 hours; timebox, not a completion guarantee.

## Execution Contract

Use a hybrid risk-first sequence. Numbering is a valid topological order, not a
requirement to serialize independent work. A dependency must be complete with its
actual evidence before a consumer starts. In particular, task 2.6 is the native
feasibility barrier before extensive UI work; independent domain/service tasks may
progress while native runs are pending. Missing target access is a prerequisite
gap, not a passed test or permission to remove Windows/macOS/Wayland.

Each task is a 2–4-hour focused-work estimate/timebox, excluding compiler/host/human
waiting. If it exceeds that bound, stop and split the remaining implementation
with preserved requirements/dependencies rather than mark an incomplete task done.
Native access, dependency resolution/system packages and any external CI execution
need appropriate authorization; no installs, remote runners, pushes or release
uploads are granted merely by this task-planning document.

The parent/integration owner controls shared manifests, module declarations and
cross-file contracts, shared fixture registration and the `tests/ui.rs` aggregator.
Leaf UI tests have separate modules so workers need not edit that shared file.
At most three implementation workers, no recursive fanout.
Never run two tasks concurrently if their actual write sets overlap (including
Cargo.lock, module registration, exporter or shared fixtures), even if their graph
dependencies permit it. Each worker owns only assigned paths, preserves others'
changes, and does not commit/push/deploy. Sensitive authorization/evidence changes
receive parent review. Select actual available specialist profiles at dispatch;
the plan does not pretend to pin future serving models or isolate workers.

TUI library/default compatibility and both consumer lock graphs stay protected.
No target writes against real operator repositories in automated tests; use temp
fixtures and controlled helper processes. No green skips, missing-fixture returns,
copied expected values from production algorithms, or metadata-only UI assertions.
Do not change approved requirements/design to simplify a failing implementation.

## Portable Visual Quality Workflow

Use the installed `impeccable` skill by name, not a copied installation path.
Discover its base directory/launcher from the active harness's skill metadata and
follow its current instructions. Do not assume a home directory, repository-local
skill folder, OS path separator or global executable. Missing skill/launcher is
an explicit prerequisite failure, not permission to install/update it or use an
unrelated fallback. Run its context setup once per implementation session against
the resolved Desktop source target; follow its documented failure fallback if
context loading fails. Do not repair skill/config drift as a side effect.

Resolve the implementation source root from the explicitly chosen source checkout
or trusted repository metadata. Resolve package manifests by package identity and
Cargo metadata, validating membership in that source tree. In the commands below,
`ENGINE_MANIFEST` and `DESKTOP_MANIFEST` are discovered native paths, not baked-in
locations. `ENGINE_MANIFEST` is the manifest of the workspace that holds `vfa-engine`
and `vfa-tui` (`Cargo.toml` in the `workspace_root` that `cargo metadata` reports for
either crate; `tools/Cargo.toml` since 2026-12-22), so C1 and C2 cover both crates and
C3 can name a target in either. With one crate's own manifest, `cargo test` would
skip the other crate's tests.
Run repository-relative checks from the resolved source root. `Paths`
fields identify proposed relative source ownership, not runtime path constants;
each worker packet must resolve them to a concrete bounded write set at dispatch.
Keep the app's operator-selected data checkout distinct from its source/build
checkout. Never select either implicitly from CWD.

The operator/test invocation supplies the evidence destination explicitly. Resolve
native paths and pass them as structured arguments; do not assume a fixed output
folder, user name, drive, temporary directory or file URL. Store report/image links
relative to the selected evidence bundle where possible. Test a relocated source
checkout and destinations containing spaces/Unicode; absent/ambiguous roots,
missing skill, unwritable output and malformed arguments fail explicitly without
silent fallback or writes elsewhere. Do not execute untrusted discovered helpers.

This is a native Linux/macOS/Windows GPUI **Operate** surface. Impeccable provides
design judgment, not GPUI platform support: its shipped native audit guidance is
mobile-oriented, so adapt only applicable hierarchy, typography, spacing, theme,
contrast, focus, scaling, state and window-resizing heuristics. Mark mobile-only
checks not applicable with reasons; assess desktop-specific behavior using the
approved desktop requirements and actual native evidence. Unsupported desktop
assessments remain UNVERIFIED, never an inferred pass. Do not run web-only browser
overlays, `live`, `generate` or the HTML/CSS detector against Rust/native windows.

Before the first UI edit, follow Impeccable's context/new-surface prerequisites,
resolve product/visual authority without inventing missing facts, and load its
craft-floor guidance. Obtain any missing visual-direction decisions without
altering the approved architecture. Later critique/audit is read-only; refinement
preserves identity, factual copy, behavior, safety contracts and native affordances.
Use one initial batched inspection across required backends/themes/window states,
one prioritized fix batch, and at most one native confirmation round. Reuse fresh
workflow captures instead of adding redundant screenshot passes. Unresolved
blockers stop acceptance and require a reviewed replan, not an open-ended polish
loop. Neither screenshots nor a visual score replace real AT or performance runs.

## Check Registry

Commands/targets below are **proposed acceptance interfaces** unless already
present. Task owners implement their named harnesses before invoking them. Their
names/checkboxes are not evidence of a passed test. Native commands run on the
stated native host with explicit absolute evidence paths and record actual backend.
All shell invocations use the repository's `rtk` wrapper.

Check groups are stage-scoped: execute every target owned by the current task and
its completed dependencies; do not require a future task's still-unimplemented
test target. The completion gates explicitly run the full assembled suites. A
missing target already owed by a completed task is a failure, not an allowed skip.

### C1: Legacy Rust and compatibility

Run default `cargo fmt --manifest-path "${ENGINE_MANIFEST}" --all --check`,
`cargo clippy --manifest-path "${ENGINE_MANIFEST}" --all-targets --locked -- -D warnings`
and `cargo test --manifest-path "${ENGINE_MANIFEST}" --locked`, plus the new
`--test core_contracts` golden/public-import checks. Preserve existing supported
Linux/macOS targets; this does not claim Windows TUI support.

### C2: Presentation-free engine boundary

Run `cargo check --manifest-path "${ENGINE_MANIFEST}" --no-default-features --lib --locked`
and `cargo test --manifest-path "${ENGINE_MANIFEST}" --no-default-features --lib --test core_contracts --locked`.
The planned `tools/vfa-tui/tests/check_feature_boundary.py` checks the shared engine's
normal dependency subtree, resolved under each consumer lock graph, for terminal/
GPUI leakage. GPUI is expected in the whole Desktop graph, not forbidden there.
Task 1.2 first checks the engine graph; task 1.6 adds behavioral checks under the
Desktop graph once both consumer foundations exist.
Port platform-dependent test helpers; do not gate domain tests away.

### C3: Named engine contracts

For each named task target run
`cargo test --manifest-path "${ENGINE_MANIFEST}" --no-default-features --locked --test <TARGET>`.
Repeat relevant contract tests with default features and run C1/C2 before merging
shared changes. Targets are named explicitly in each task's owned paths.
From task 1.6 onward each shared-engine change also runs the C4 `engine_contracts`
target under Desktop's lockfile; the parent wires its shared regression cases.

### C4: Pinned GPUI build and in-process UI tests

Run Desktop fmt/clippy/all-targets check and tests with
`--manifest-path "${DESKTOP_MANIFEST}" --locked`; UI target is
`cargo test --manifest-path "${DESKTOP_MANIFEST}" --test ui --locked`.
Kit `test-support` is a same-version dev dependency. Assertions drive actual
callbacks/state, not labels alone. Verify production dependency closure separately.
From task 1.6 onward also run `cargo test --manifest-path "${DESKTOP_MANIFEST}" --test engine_contracts --locked`.
That target reuses independent shared-engine fixture cases, including every new
portability regression, under Desktop's actual dependency resolution. C3 results
under the TUI lockfile alone do not satisfy this second-graph behavioral check.

### C5: Early native bootstrap and ownership admission

Implement a main-thread `native_smoke` test target (`harness = false`, explicitly
selected), then run `cargo test --manifest-path "${DESKTOP_MANIFEST}" --test native_smoke --locked -- --scenario admission --backend <BACKEND> --evidence-dir <DIR>`.
Admission covers actual bootstrap/bridge/process cleanup on Linux X11 and Wayland,
macOS ARM64 and Windows x64 MSVC. Root-first exit, descendants, inherited Windows
jobs, shutdown and missing prerequisites are negative scenarios. No compile-only
or headless-only result passes this barrier.
Task 1.4 runs the narrower `--scenario bootstrap`; task 2.6 later runs the full
`--scenario admission`. Bootstrap success alone cannot complete task 2.6.
Task 4.7 adds `--scenario worker_shutdown` using real governance/SQLite workers,
which did not yet exist during the earlier process/bootstrap admission.

### C6: Process/output/privacy stress contracts

Run C3 targets `process_contracts`, `output_budget`, `streaming_redaction` and
`lifecycle`; compile the std-only Rust helper into temporary test output with the
test toolchain, not a published binary pointing inside excluded tests. Include
64 MiB unterminated output, all-buffer high-water accounting ≤8 MiB, long/EOF PEM,
slow/disconnected UI, protocol/display separation and reaped descendant evidence.
Task 2.1 supplies `process_contracts`, task 2.4 supplies `output_budget`, task 2.5
supplies `streaming_redaction`, and task 2.6 supplies `lifecycle`. Earlier owners
are not blocked by later targets; C6 at final closure runs all four.

### C7: Authoritative exporter and legacy modes

Run `node --test tests/export-plan.test.mjs tests/export-apply.test.mjs` after
those tests exist, plus existing `tests/test-vfa-export-coverage.test.mjs`,
`tests/test-codex-plugin-marketplace-install.test.mjs` and
`tests/export-cursor-kiro-skill-notice.test.mjs`. Test the actual Node planner and
legacy output, Codex final bytes/transforms and per-path effects, not Rust copies.
Task 5.1 runs planner plus existing legacy tests; task 5.2 adds apply tests. Later
export integration and final closure run the complete set.

Note (2026-12-10): that notice test was removed in `1613089f` (merged via
`596235c6`) when Cursor and Kiro gained skill export;
`tests/export-skill-references.test.mjs` replaced it and pins the reverse
(skills are installed and the exported agents name them). Task 5.1's
seventeen-pass C7 tally was recorded at `1c933119`, when the notice test still
ran.

Note (2026-12-11): the A9 correction (an approved plan refuses a new file that a
directory's default ACL keeps narrower than its recorded mode, instead of widening
it with fchmod) and its RED/GREEN evidence are recorded in evals/task-5.2.md.

### C8: Complete native workflows and assistive technology

Extend `native_smoke` with `--scenario workflows`, running on the same four native
backend configurations as C5. Separately run the planned `native_accessibility`
target with explicit evidence directory and platform AT/version. Real keyboard,
focus, screen-reader, IME/clipboard, theme and 200% scale observations are required;
headless pixels/semantic trees are not substitutes. Missing human/native evidence
is UNVERIFIED and blocks final acceptance, not a completed task.
Accept provenance-bound human observation records with platform/AT versions,
procedure, actual observations, exact source/build identity and reviewer
attribution. Presence checks cannot attest that an observation actually happened;
the parent reviews the underlying records rather than manufacture a PASS label.
Task 7.1 implements/runs workflow scenarios; task 7.2 adds native AT capture. The
complete C8 gate and task 8.3 require both, not an AT-only checklist or early stub.

### C9: Fixed performance protocol

Implement `tests/performance.rs` plus committed fixture/corpus and run
`cargo test --manifest-path "${DESKTOP_MANIFEST}" --test performance --locked -- --evidence-dir <DIR>`
on approved reference configurations. Use the exact requirements protocol,
sample counts/pacing/distribution, pressure overlap, raw samples and nearest-rank
p95. Reject empty/changed fixtures, excluded slow samples and absent backend runs.

### C10: Packages, licenses and clean-machine launch

Implement `scripts/check-vfa-desktop-package.py` and packaging manifests to build,
inventory, checksum and verify each target's relocatable artifact. Run C8 workflows
from the unpacked artifact and unrelated CWD on a clean native target with a
selected local checkout. Missing helpers/assets/notices/signing disclosure fail.
Verify the existing TUI Cargo package/semver gate from a clean controlled source
snapshot, without `--no-verify`, dirty-gate bypass or unauthorized Git commits.

### C11: Cross-consumer CI and repository gates

Run `node --test tests/gpui-ci-contracts.test.mjs` and validate local workflow definitions, dependency/source/license target
policy and path-filter fixtures, then `npm run validate` and available local
regression gates. Defining the pipeline is not executing its native jobs. At final
closure also run spell/Markdown lint and all affected C1–C10 gates. Regenerate only actually affected catalog/integrity
artifacts, integrity last on its own. Workflow edits are local code; running
external CI, pushing or publishing requires separate authorization.

### C12: Task structure and final evidence readiness

Current plan check: `python3 .kiro/specs/gpui-desktop/verify.py --tasks --self-test`.
Future `scripts/verify-gpui-desktop-readiness.py --evidence-dir <DIR>` checks exact
commit/lock hashes and requirement-to-actual-test/native artifacts. Its own missing,
stale, mismatched-target and fake-passed-skip fixtures must fail. It validates
evidence provenance/coverage, not the truth of an arbitrary PASS label; parent
reviews underlying assertions and native observations before completion.

### C13: Impeccable native visual audit and refinement

Task 7.4 uses `impeccable critique` and `impeccable audit` guidance against actual
native workflow captures/source; task 7.5 uses `impeccable polish` for the scoped
remediation batch. Resolve the installed skill/targets/output as described above;
these are skill workflows, not a claim of GPUI support in its mobile/web tooling.
Record target/build/lock identity, OS/backend, theme, window size/scale, fixture
state, procedure and image references. Cover catalog/search/details, governance,
jobs, trust/confirmation, export and audit/report paths in light/dark themes,
narrow/wide windows and 200-percent scale, including loading, empty, long-content,
unavailable/stale, permission/disabled and partial/failure states.

The report prioritizes P0-P3 findings by user impact and names the exact scene and
owned source, applicable approved criterion, recommendation and supporting image
or interaction observation. P0/P1 findings block acceptance; disposition lesser
findings with rationale and owner. A score, clean detector or screenshot presence
alone cannot close a finding. Parent reviews actual images and native interaction
evidence, including desktop-specific keyboard/focus/modal behavior. Missing or
stale captures, wrong-backend labels and hidden controls are negative fixtures.

Task 7.5 records before/after evidence and reruns C4/C8/C9 on the final build; batch
native confirmation with required AT/performance observations to avoid redundant
inspection rounds. No stale pre-refinement acceptance transfers silently. C12's
readiness verifier rejects unresolved P0/P1, missing dispositions, broken image
links, missing relocation tests, source/build mismatch or a bypassed visual gate.

## Admission and Completion Gates

- G1: 1.4 and 2.6 require real Linux X11/Wayland, macOS ARM64 and Windows x64
  bootstrap/process/runtime evidence before epic 6. Independent epics 3/4/5 service
  work may proceed only where its own dependencies are complete.
- G2: evidence admission, current trust and single-use confirmation are mandatory
  before real helper/target-write wiring; a mock screen is not functional progress.
- G3: task 7.1 built-binary workflow acceptance precedes packaging. Task 8.1 repeats
  workflows on unpacked artifacts; 7.2 AT and 7.3 performance remain mandatory final
  gates without unnecessarily preventing package construction. Task 7.1 does not
  depend on 8.1, avoiding a packaging loop.
- G4: final completion requires native visual/AT/performance/package evidence for
  every target, all criterion-specific tests and unchanged compatibility/data
  contracts. A missing host/tool/human observation remains a blocker, not PASS.
- G5: tasks 7.4/7.5 require Impeccable-guided visual audit and one bounded refinement
  cycle, portable path checks and final-build native evidence before 8.3. Packaging
  may begin after 7.1, but any later UI change invalidates affected package evidence;
  rebuild/recheck the final artifact before readiness rather than reuse old proof.
- User implementation authorization is still required after review of this plan.
  This task list authorizes no commit/push/publication or external CI operation.

## Suggested First Implementation Wave

After explicit authorization, start 1.1, then 1.2. Once the boundary is verified,
1.3 and 1.4 may run independently where write sets permit; 5.1 is also independent
against the approved exporter contract. Parent serializes manifest/module wiring
and approves each bounded worker packet. Do not dispatch the entire backlog or
silently continue past a failed native feasibility gate.
Task 8.2 can define local CI early after its foundation dependencies; it does not
wait for the native evidence that its future jobs are intended to produce. Remote
execution still requires explicit authorization and cannot be inferred from YAML.
