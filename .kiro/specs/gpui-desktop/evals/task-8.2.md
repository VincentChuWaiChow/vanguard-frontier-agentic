# Task 8.2 evaluation: installation-free CI preparation

## Authorization and boundaries

Defined before implementation for the user-authorized installation-free wave.
This is preparation only: the full task checkbox and dependencies remain unchanged.
No installs, dependency/toolchain changes, remote CI, pushes, global configuration
or unrelated edits. Parent owns module/manifest wiring, evals, serialized Cargo
and separate no-reply local commits. Preserve other workers' files.

## Observable checks

- Preserve existing TUI jobs/steps, permissions and pinned actions; extend both
  push and pull_request filters to actual shared engine/exporter/schema inputs.
- Add Desktop static-contract workflow explicitly labeled not native acceptance.
  No install/setup steps, uploads, remote dispatch, invented runner labels or
  continue-on-error. Use existing Ubuntu/checkout convention and available tools.
- Run bootstrap documents-only self-test (18 negative fixtures), feature-boundary
  self-test (31 negative fixtures) and a dependency-free Node workflow grader.
- Grader reads actual workflow filters/steps. Removing required consumer triggers
  or static commands, adding continue-on-error or mislabeling static acceptance
  must fail mutation checks. Detached expected lists alone are insufficient.
- Register the local grader in repository validation without weakening existing
  checks; parent regenerates covered integrity after all covered bytes settle.
  Full npm validation, scoped docs/lint and exact scope/approval checks pass.

## Deferred full obligations

Native jobs/capability, both locked execution graphs, cargo-deny/source/license
policy and remote execution are UNVERIFIED. Static workflow checks do not complete
8.2. Status at contract definition: checks defined before implementation.

## Local results and bounded review

| Criterion | Result | Evidence |
| --- | --- | --- |
| Static workflow/mutants | PASS | node --test tests/gpui-ci-contracts.test.mjs exits 0: 27 tests, zero skips; actual event filters/commands inspected |
| Bootstrap documents | PASS static only | check_bootstrap.py --manifest-path tools/vfa-desktop/Cargo.toml --documents-only --self-test: 18 mutants reject; live compiler/archive/graph explicitly unverified by this command |
| Boundary self-test | PASS static only | check_feature_boundary.py --self-test: 31 mutants reject; no Cargo invocation |
| Existing TUI policy/steps | PASS | Parent comparison against pre-change source and grader hash preserves complete permissions/concurrency/env/jobs tail |
| Repository gate | PASS | npm run validate exits 0 including the new 27-check gate; final covered integrity write/readback also exits 0 |
| Native/both-lock/supply-chain | UNVERIFIED | No native CI execution, renderer, Desktop build, cargo-deny policy or full task 8.2 completion |

Status: static CI preparation graded (see table); native, both-lock and
supply-chain obligations UNVERIFIED; full task 8.2 unchecked.

Independent TypeScript reviewer (configured gpt-6.1-sol/high, read-only) found
that an extra top-level TUI defaults/shell mapping could execute true instead of
the original scripts without changing the protected tail. Parent added the exact
mutation and reproduced RED: the old grader wrongly accepted it. The bounded
repair allowlists existing root keys and requires block mapping containers. The
new alternate-shell and inline-event mutations both reject; all 27 checks pass.

One built-in implementation worker owned only two workflows and the new Node
grader; its serving model/effort are unobservable. Parent owns package validation
wiring, generated gate count/integrity, tests, repair and local commit. No setup
actions were added to the Desktop workflow; existing TUI setup steps are preserved.

Full repository validation completed locally without installs. Covered test bytes
changed during the review repair after the first integrity gate, so parent also
regenerated and independently rechecked final integrity; the full run executed
the repaired Node grader. No intervening covered changes followed those checks.

2026-12-10: `vfa-tui-ci.yml` gained a no-default-features clippy step and the
live feature-boundary check, so the grader's preserved TUI hash was re-captured
(`fdccd8db`). Full-SHA action pins are masked before hashing, and the Desktop
checkout must be a full-SHA pin rather than one exact SHA, so a Dependabot bump
still passes.

## Continuation (2026-12-10): Linux x64 compile gate and cargo-deny

Authorization: the owner asked to "Add the smallest sustainable Desktop compilation
gate: pinned toolchain plus committed lockfile", to verify shared-engine behavior
under both consumer dependency graphs, and to reuse cargo-deny for the Desktop graph
without weakening the TUI policy (R16.6). It does not implement the native matrix.

`gpui-desktop-ci.yml` keeps the `static-contracts` job unchanged and adds
`linux-x64-compile` on `ubuntu-latest`. The job installs only the four header
packages the Linux graph links at build time, then installs the toolchain whose
numeric pin it reads from `rust-toolchain.toml`. It then runs `fmt --check`,
`clippy --locked --all-targets -- -D warnings`,
`clippy --locked --test native_smoke -- -D warnings`, `test --locked` (the
ordinary headless tests, including the ten shared engine cases) and cargo-deny at
the TUI gate's action pin with `tools/vfa-desktop/deny.toml`. `native_smoke` is
`test = false`, and Cargo's `--tests`, which `--all-targets` includes, selects only
`test = true` targets, so the second clippy step names it: it is linted, never
run. The workflow also triggers on `tools/vfa-tui/**`, so an engine change runs
the shared cases under both lock graphs. The workflow and the job are both
labeled "not native acceptance".

`deny.toml` mirrors the TUI policy, with three marked differences: the alpha's
three native targets, `0BSD` (`enum-iterator`, reached through gpui-component) and
no `deny` list (the R12.6 bans keep GPUI out of the TUI). It has zero advisory
exceptions. RUSTSEC-2026-0543 (chrono unmaintained, informational) reaches Desktop
only through gpui-base, gpui-component, gpui-pre and gpui-pre-scheduler, and the
TUI graph has no chrono. It is one of eight transitive unmaintained advisories in
the Desktop graph. With `unmaintained = "all"` added to a scratch copy of the
policy, cargo-deny 0.22.3 fails advisories on RUSTSEC-2026-0543, RUSTSEC-2024-0384
(instant), RUSTSEC-2024-0436 (paste), RUSTSEC-2026-0192 (ttf-parser),
RUSTSEC-2026-0206 (rustybuzz), RUSTSEC-2026-0370 (zvariant), RUSTSEC-2026-0371
(zbus_names) and RUSTSEC-2026-0372 (zvariant_derive), while the TUI graph still
passes. None of the eight lists a patched version. cargo-deny checks unmaintained
crates (since 0.22.0) and unsound crates (since 0.19.1) only in the default
workspace scope and does not report a transitive match, so none needs an
exception. A second refuter found that the same default hid nine transitive
unsound advisories on heapless 0.9.3 (RUSTSEC-2026-0574 to RUSTSEC-2026-0582,
reached through gpui-pre and gpui-pre-sum-tree), all patched in 0.9.4. With
`unsound = "all"` in a scratch copy, the intermediate `edddef41` lock (serde
refreshed, never committed) fails advisories with exactly those nine; after
`cargo update -p heapless --precise 0.9.4`, a two-line
lock change, the same probe passes. The TUI graph's one transitive unsound
advisory, RUSTSEC-2026-0486 on rustix 1.1.4 (patched in 1.1.6), is already on
`develop` and is left to a TUI follow-up. The policy leaves both scopes unset, as
the TUI policy does, so a later cargo-deny that widens them fails this gate for
review. Against the `42c3bcd3` lock the same policy fails: `advisories FAILED`
with exactly three `error[yanked]`, for serde, serde_core and serde_derive 1.0.229
(the crates.io index marks all three yanked). The Desktop lock therefore moves
those three to 1.0.230, the version the TUI lock already used, and heapless to
0.9.4. The committed lock is `ec550290`, and `provenance/toolkit.json` records
its hash.

| Criterion | Result | Evidence |
| --- | --- | --- |
| Workflow grader and mutants | PASS | `node --test tests/gpui-ci-contracts.test.mjs`: 56 tests, 0 skipped. Every step of the compile job is pinned field by field (comments are not compared), and 25 compile-job mutants reject (unlocked builds, floating toolchain, masked failures, changed pins, secrets, other runners, native labels, extra jobs, and a `native_smoke` lint that is dropped, unlocked, folded into `--all-targets` or run) |
| Same commands, local Linux x86_64, lock `ec550290`, 1.99.1 | PASS | `fmt --check`, `check --locked --all-targets`, `clippy --locked --all-targets -- -D warnings` and `clippy --locked --test native_smoke -- -D warnings` exit 0; `test --locked`: 20 passed (bridge 4, engine_contracts 10, process_contracts 4, startup 1, ui 1), 0 failed, 0 ignored |
| `native_smoke` outside `--all-targets` | PASS | Reproduced on a scratch crate with 1.99.1 and a type error in a `test = false` target: `clippy --all-targets`, `--all-targets --test smoke` and `--tests --test smoke` exit 0; `--test smoke` alone fails with E0308. Hence the separate step |
| Unmaintained and unsound scope | Disclosed; heapless fixed | Scratch policy with `unmaintained = "all"`: Desktop exits 1 with the eight advisories above; the TUI exits 0. With `unsound = "all"`: Desktop exits 1 with the nine heapless advisories at the intermediate lock `edddef41` and 0 at `ec550290`; the TUI exits 1 on RUSTSEC-2026-0486 (on `develop` already) |
| Bootstrap provenance | PASS | `check_bootstrap.py --toolchain 1.99.1 --self-test`: 18 mutants reject; the actual compiler, cached archives and normal feature graph match the provenance |
| cargo-deny, both graphs | PASS (local 0.22.3) | Same argument order as the action: `advisories ok, bans ok, licenses ok, sources ok` for Desktop and for the TUI; only `multiple-versions = "warn"` duplicates are printed |
| Toolchain inside the cargo-deny action | PASS (first CI run) | Source: the action's `entrypoint.sh` at the pinned SHA runs `rustup show \|\| rustup toolchain install` in the manifest's directory, and cargo-deny 0.22.2 (krates 0.22.1) runs `cargo metadata` with that directory as its working directory. Run: at `49671f8a` (Actions run 48635213485, job 149469595348) rustup in the action's `rust:1.85.0-alpine3.20` image reported the override toolchain not installed, then installed `1.99.1-x86_64-unknown-linux-musl`, active because "overridden by '/github/workspace/tools/vfa-desktop/rust-toolchain.toml'" |
| The job in GitHub Actions | PASS (first run, Linux x64 only) | Same run: every step succeeded and none was skipped. Header packages installed on a fresh `ubuntu-latest` runner; fmt, both clippy steps and the tests used 1.99.1 (`x86_64-unknown-linux-gnu`); tests: 20 passed (bridge 4, engine_contracts 10, process_contracts 4, startup 1, ui 1); cargo-deny 0.22.2, the action's pinned release: `advisories ok, bans ok, licenses ok, sources ok`, with 63 `warning[duplicate]` and no error. The cache was empty (`No cache found.`) and was saved. CI on `1f5c8fa5` (Actions run 48643821822, job 149500320041) restored it (`Cache hit for: v0-rust-linux-x64-compile-Linux-x64-2c31b657-cc87c981`, `Cache restored successfully`) and passed every step: the same 20 tests and `advisories ok, bans ok, licenses ok, sources ok`, with 63 `warning[duplicate]`; its rustup override notice before installing 1.99.1 is the same as in the first run |
| Native jobs, other targets, supply-chain acceptance | UNVERIFIED at 2026-12-10; partly superseded 2026-12-18 | At 2026-12-10: no macOS, Windows, X11 or Wayland job; compile-only and headless-only evidence for Linux x64 (R12.5). Since then: `native-runner-probe.yml` runs `native_smoke` bootstrap probes on `macos-15` and `windows-2025` (WARP, software render); the local Windows 11 reference host passes the bootstrap on hardware rendering (section "Owner decision (2026-12-18): Windows 11 reference host"). Still UNVERIFIED: native X11/Wayland jobs, every scenario beyond bootstrap, Windows headless tests in CI, other targets and supply-chain acceptance |

An independent refuter of this continuation found the `native_smoke` gap and the
advisory comment that named only chrono; both are corrected above. A second
refuter found the hidden heapless advisories, the inherited header's claim that
other advisories surface as warnings, and an unwrapped line; all three are
corrected above and in the Desktop `deny.toml`. The TUI `deny.toml` header
still makes the warnings claim; correcting it is a TUI follow-up. A third
refuter found the cargo-deny action's toolchain row marked PASS from source
reading alone, and wording errors in the version and lock history, all
corrected. The row then read NOT RUN until the first CI run passed it.

Status: compile gate prepared, verified locally and by its first CI run (Linux x64
only); full task 8.2 unchecked.

## Continuation (2026-12-18): native runner probe and Windows container feasibility

Authorization: on 2026-12-18 the owner authorized, under R16.6, building the
native runner probe planned on 2026-12-13 for both `macos-15` and
`windows-2025`, plus the expected-to-fail Windows container feasibility job on
`microsoft/windows` pinned by digest. Docker-OSX gets no CI job. Every result
below is a probe, not native acceptance (R12.5), and task 8.2 stays unchecked.

Scope: a new workflow, `.github/workflows/native-runner-probe.yml`.
`gpui-desktop-ci.yml` keeps its jobs and steps, so its grader still pins them.
`native_smoke.rs` and its evidence schema do not change; runner image identity
goes in a `runner-image.txt` sidecar beside the evidence.

Image pin, read from the MCR registry on 2026-12-18:
`mcr.microsoft.com/windows:ltsc2019` is the manifest list
`sha256:cfc40657d23ef715a42d3261fcef8b5b40a7d9bd3429c2a5874e241244a76760`
with one entry, windows/amd64 `10.0.17763.9625`. The `windows-2025` host is
build 10.0.26100, so process isolation cannot run it; the job asks for
Hyper-V isolation, which hosted runners may not offer.

Capability criteria (observations; a failing probe is a result, not a defect):

- C-A, static shape, deterministic grader: the workflow parses; job
  `native-probe` runs a matrix of exactly `macos-15` (backend `macos`) and
  `windows-2025` (backend `windows`); job `windows-container-feasibility` runs
  on `windows-2025`; every job sets `continue-on-error: true`; the only
  permission is `contents: read`; every `uses:` is a 40-hex commit SHA; the image
  is pinned by `@sha256:` digest and run with `--isolation=hyperv` and
  `--network none`; every job name says "probe, not native acceptance"; the
  probe runs `native_smoke` with `--locked --test native_smoke -- --scenario
  bootstrap`; every upload step runs `if: always()`; nothing reads `secrets.`.
- C-B, first CI run: each of the three jobs finishes within its timeout and
  uploads an artifact holding `runner-image.txt`. The `native_smoke` outcome
  (`PASS` or `FAIL`, with `observation.gpu` and the failure reason) is recorded
  as found.

Regression criteria (pass^k over the local gate runs):

- R-1: `node --test tests/gpui-ci-contracts.test.mjs` passes; only header
  comments of the pinned workflows change.
- R-2: `python3 .kiro/specs/gpui-desktop/verify.py --design --tasks --self-test`
  passes.
- R-3: `npm run validate`, `npm run lint:spell` and markdownlint pass.
- R-4: no code under `tools/` changes; only `tools/vfa-desktop/README.md` prose.
- R-5: task 8.2 stays unchecked.

Prediction, recorded before the first CI run: the `macos-15` leg ends `FAIL`
with `observation` null and `child_exit_code` 0, whatever the runner can do.
`src/lib.rs` notes that on macOS `cx.quit()` ends in
`-[NSApplication terminate:]`, which exits inside the event loop, and the
`native_smoke` child writes its observation only after `run()` returns. That
leg therefore shows only that `native_smoke` builds and runs on the runner and
whether it hangs. Making it informative means writing the observation before
`cx.quit()` on macOS, a harness change left to the owner. On Windows,
`lockfile_sha256` hashes `Cargo.lock` as checked out; the repository has no
`.gitattributes`, so a CRLF checkout may record a hash that differs from the
LF lockfile (unconfirmed).

Results (2026-12-18; C-B from the first CI run):

| Criterion | Result | Evidence |
| --- | --- | --- |
| C-A | PASS | actionlint 1.7.7 exit 0; scratch grader passes and rejects eight mutants (continue-on-error false, tag for digest, `contents: write`, isolation dropped, `macos-latest`, `--locked` dropped, upload `if: success()`, sidecar after the toolchain step) |
| C-B | PASS | run 50278906801 (2026-12-18, commit `42de25a0`): all three jobs finished within their timeouts and uploaded an artifact holding `runner-image.txt`; outcomes below |
| R-1 | PASS | `node --test tests/gpui-ci-contracts.test.mjs` exit 0 |
| R-2 | PASS | `verify.py --design --tasks --self-test` exit 0 |
| R-3 | PASS | validate (cfn-lint at the pinned 1.61.0), lint:spell and markdownlint exit 0 |
| R-4 | PASS | `git diff --stat -- tools/` shows only `tools/vfa-desktop/README.md` |
| R-5 | PASS | task 8.2 stays `- [ ]` |

Refuter findings and their resolution: the macOS leg cannot pass as the
harness stands (recorded as the prediction above, not fixed here, because the
authorization covers the CI probe only); the sidecar steps ran after steps that
can fail, so they now run right after checkout and the grader checks the order;
R-4 was narrowed to code, since the README gained prose. The docs refuter found
no inconsistency.

First CI run (run 50278906801, probe evidence, not native acceptance):

| Job | Runner image | `native_smoke` outcome | Evidence |
| --- | --- | --- | --- |
| `macos-15` | macos15 20261215.0602.1, ARM64 | FAIL, as predicted | `observation` null, `child_exit_code` 0, `timed_out` false, 2037 ms; `platform_arch` aarch64 |
| `windows-2025` | win25-vs2026 20261213.340.1, X64 | PASS | `native_frame_progress_observed` true, 6 painted quads, `event_loop_returned` true, 698 ms; `gpu.device` "Microsoft Basic Render Driver", vendor 0x1414, `software_emulated` false |
| `microsoft/windows` container | win25-vs2026 20261213.340.1, X64 | FAIL, as expected | image pulled by digest; `docker run` exit -1073741515 (0xC0000135, `STATUS_DLL_NOT_FOUND`): the test binary did not load, so no evidence file was written |

What the run shows:

- macOS: the prediction held. `native_smoke` builds and runs on `macos-15`
  arm64 and does not hang, but the leg says nothing about windowing until the
  harness writes its observation before `cx.quit()` (owner decision).
- Windows: the bootstrap opens a native window and paints on the hosted
  runner, but not on a GPU. "Microsoft Basic Render Driver" is the WARP software
  rasterizer (Microsoft Learn, "Windows Advanced Rasterization Platform (WARP)
  Guide": Microsoft Basic Render Adapter lets WARP appear in DXGI adapter
  enumeration as the fallback for systems with no GPU). `software_emulated`
  reports false for it, so the rule above ("counts toward GPU rendering only if
  `gpu.software_emulated` is false") would admit a software render. This pass
  does not count toward GPU rendering; the rule needs the WARP adapter
  (vendor 0x1414) treated as software, a harness change left to the owner.
- Container: the binary fails to load in the pinned image. Which DLL is
  missing is not recorded (Windows does not name it in the exit code); the
  MSVC runtime is a candidate, unverified.

Status: probe workflow verified statically and by its first CI run; macOS
uninformative until the harness changes; Windows native window and paint
observed on WARP, not GPU; container not loadable; full task 8.2 unchecked.

## Harness change (2026-12-18)

The owner approved both harness changes proposed above. They touch
`tools/vfa-desktop/tests/native_smoke.rs` only, so R-4 ("no code under
`tools/` changes") applies to the first change set, not to this one.

Capability criteria:

- H-1: on macOS the child writes its observation before `cx.quit()` and
  records `quit_requested: true`; other platforms keep writing after the event
  loop returns and record `event_loop_returned: true`.
- H-2: the parent accepts `quit_requested` in place of `event_loop_returned`
  only when the requested backend is `macos`; exit code 0, no timeout, the
  backend match, frame progress and painted quads are still required.
- H-3: `gpu.software_render` is true when the adapter flag is set or the
  device is "Microsoft Basic Render Driver"; `gpu.software_emulated` stays the
  raw flag.

Regression criteria:

- HR-1: the README fmt, clippy (`--all-targets` and `--test native_smoke`) and
  headless test commands pass with the pinned compiler.
- HR-2: a local Linux X11 bootstrap still passes with `event_loop_returned`
  true and no `quit_requested`.

Results:

| ID | Result | Evidence |
| --- | --- | --- |
| H-1 | PASS | run 50285297238: macOS observation has `quit_requested` true and no `event_loop_returned`; Windows has `event_loop_returned` true and no `quit_requested` |
| H-2 | PASS | run 50285297238: macOS parent PASS with exit 0, no timeout, backend match, frame progress, 6 painted quads and `quit_requested` true; Windows PASS on `event_loop_returned` |
| H-3 | PASS | run 50285297238: Windows device "Microsoft Basic Render Driver" with `software_emulated` false and `software_render` true |
| HR-1 | PASS | compiler 1.99.1: fmt clean, both clippy commands clean, headless tests pass |
| HR-2 | PASS | local X11 run: outcome PASS, 6 painted quads, `event_loop_returned` true |

Re-run (run 50285297238, commit 85a2e3ab): the macOS job on `macos-15`
passed (`quit_requested` true, 6 painted quads). The Windows job on
`windows-2025` passed on the Microsoft Basic Render Driver (`software_render`
true), so it does not count toward GPU rendering. The `microsoft/windows`
container job failed as expected: the sidecar records `exit_code=-1073741515`
(0xC0000135, STATUS_DLL_NOT_FOUND, decoded from the value, not named in the
logs), the log ends with "Process completed with exit code 1", and no
observation was written. These are probe results, not native acceptance. The
binaries were built from the pull request merge ref 77347375, not 85a2e3ab
itself.

Status: harness change verified locally and by the run 50285297238 probe; task
8.2 stays open for native acceptance.

## Container debug (2026-12-18)

The owner asked to make the Windows container run the test. This amends C-A:
the job now pins `mcr.microsoft.com/windows/server:ltsc2025` (manifest list
`sha256:a393204e7ff674dfdd6de98bceec3ae9954bb3191c072924f5a1ea6ff1bc94ae`,
read from the MCR registry on 2026-12-18) and runs it with
`--isolation=process`, which the 10.0.26100 host allows for a 26100 image.
Microsoft publishes no `windows` image for 26100; `windows/server` is the
full-API image for that build. The Docker CLI reference (Context7,
`/docker/cli`) lists `default`, `process` and `hyperv` for `--isolation`.
The job is no longer labelled expected to fail.

Why the earlier runs could not load, and what the job now does about each
cause, in the order the binary would meet them:

1. Missing DLL: `dumpbin /dependents` writes the binary's imports to
   `imports.txt`, and a check in the image writes `dll-presence.txt`. A
   missing VC++ runtime DLL (`vcruntime`, `msvcp`, `vccorlib`, `concrt`) is
   copied from the runner beside the binary and recorded with its SHA-256;
   any other missing DLL is recorded as `missing_dll=` and not copied.
2. Shader source: a debug `gpui-pre-windows` 0.3.12 compiles
   `src/shaders.hlsl` (which includes `alpha_correction.hlsl`) at run time
   from its build-time `CARGO_MANIFEST_DIR` (`src/directx_renderer.rs`). The
   job copies the `.hlsl` files to that path inside the container and records
   it as `gpui_src=`. The build stays debug, as in the native leg.
3. DirectComposition: `GPUI_DISABLE_DIRECT_COMPOSITION=1` is set, because a
   server image may lack it.

An independent review before the push added guards so that a staging fault is
not read as a probe result:

- The build step fails if `gpui_src` is not on C:, the only drive a
  process-isolated container has.
- The binary and evidence are bind-mounted from an NTFS path on C:, because
  runner-images issue 15315 moves the D: drive to ReFS. The sidecar records
  `runner_temp_fs=`.
- A failed shader copy prints `probe_staging_failed=hlsl_copy` before it exits
  with 1.

`missing_dll=` is a lower bound. It covers direct imports only, and it marks
delay-loaded DLLs, which do not stop the load.

Prediction, recorded before the run: the binary loads, and the bootstrap then
fails on the window station. A container has no visible interactive window
station, and `gpui-pre-windows` starts headless without one, so the likely
result is `FAIL` with "cannot open windows while headless". A pass would show
a window opened under process isolation on WARP, never GPU or desktop
evidence. A full Windows VM with a desktop session is the next option.

Capability criterion:

- C-C: the job finishes within its timeout, uploads `imports.txt`,
  `dll-presence.txt`, `runner-image.txt` (with `gpui_src=` and any
  `staged_dll=` or `missing_dll=` lines) and, if the binary loads, a
  `native_smoke` evidence file. The outcome is recorded as found.

Results: run 50291319541, attempt 1, on runner image `win25-vs2026`
`20261213.340.1`, at the PR merge commit `29f39f9a`:

- C-C met. The job finished, uploaded every listed file and a `native_smoke`
  evidence file, and recorded `runner_temp_fs=NTFS`.
- Load-failure cause found. `dll-presence.txt` lists `vcruntime140.dll` as the
  only import absent from the image; the other 23 non-API-set imports are
  present, `d3d11`, `dxgi`, `dcomp` and `d3dcompiler_47` among them. With
  `vcruntime140.dll` staged (`staged_dll=`, SHA-256 `EB1EE979…915A0`), the
  binary loaded. This was the 0xC0000135 of the earlier runs.
- Shader staging worked: `docker-run.log` shows both `.hlsl` files copied.
- Prediction held. The bootstrap evidence reports `outcome` `FAIL` after
  309 ms, child exit code 1, no time-out, and the log reads "Cannot open the
  native desktop window: cannot open windows while headless". The job's
  `exit_code=1` is that test failure, not a staging fault: no
  `probe_staging_failed` marker appears.

The container gets past every load and setup cause, then stops at the missing
interactive window station, which no container setting provides. It is not a
path to native acceptance. A full Windows VM with a desktop session remains
the next option; task 8.2 stays open.

## Local Windows native run (2026-12-18)

This is local native probe evidence, not native acceptance (R12.5);
acceptance is the owner's call. The owner authorized the local Windows run
under R16.6 to get a Windows bootstrap that renders on hardware, which the
`windows-2025` runner (WARP) and the container (no window station) could not
provide. Task 8.2 stays unchecked.

Host and build:

- Windows 11 Home, build 10.0.26300, x64, a laptop with two GPUs that
  `Win32_VideoController` lists as NVIDIA GeForce RTX 5080 Laptop GPU (driver
  32.0.15.9636) and AMD Radeon(TM) 610M (driver 32.0.21039.7002).
- The probe ran in the user's interactive, unlocked desktop session (session 1),
  not in a service, SSH session or scheduled task.
- rustc 1.99.1 (`58cf8f9c3` 2026-10-13, host `x86_64-pc-windows-msvc`, LLVM
  23.1.1) and cargo 1.99.1 (`5f94df478` 2026-08-27), with rustfmt and clippy,
  matching the `rust-toolchain.toml` pin. VS 2022 Build Tools 17.14.47 with the
  VC x86/x64 tools; Windows SDK 10.0.26100.0. Debug build, as in CI.
- Commit `002b4106` (`002b410649c2316679c9819341ca46cf564eb0b6`), clean tree.
  Git checks `Cargo.lock` out with LF endings here (`core.autocrlf=input`,
  `git ls-files --eol` reports `w/lf`), so the CRLF hash question raised in the
  2026-12-18 prediction does not arise on this host.

Commands, run in PowerShell from the repository root. The README gates:

```powershell
cargo +1.99.1 fmt --manifest-path tools/vfa-desktop/Cargo.toml --check
cargo +1.99.1 check --manifest-path tools/vfa-desktop/Cargo.toml --locked --all-targets
cargo +1.99.1 clippy --manifest-path tools/vfa-desktop/Cargo.toml --locked --all-targets -- -D warnings
cargo +1.99.1 clippy --manifest-path tools/vfa-desktop/Cargo.toml --locked --test native_smoke -- -D warnings
cargo +1.99.1 test --manifest-path tools/vfa-desktop/Cargo.toml --locked
```

The bootstrap, run twice, each time into a new evidence directory:

```powershell
$ev = Join-Path $env:TEMP ("vfa-win-bootstrap-" + (Get-Date -Format yyyyMMdd-HHmmss))
New-Item -ItemType Directory $ev | Out-Null
cargo +1.99.1 test --manifest-path tools/vfa-desktop/Cargo.toml --locked --test native_smoke -- --scenario bootstrap --backend windows --evidence-dir "$ev"
```

Results:

| Criterion | Result | Evidence |
| --- | --- | --- |
| fmt `--check` | PASS | exit 0 |
| check `--locked --all-targets` | PASS | exit 0 |
| clippy `--all-targets -D warnings` | PASS | exit 0, no warnings |
| clippy `--test native_smoke -D warnings` | PASS | exit 0, no warnings |
| Headless tests | PASS | exit 0; 16 passed, 0 failed (`bridge` 4, `engine_contracts` 7, `process_contracts` 4, `ui` 1; the other targets hold no tests) |
| Bootstrap pass^2 | PASS, 2 of 2 | both `outcome` `PASS`, `child_exit_code` 0, `timed_out` false; 998 ms and 793 ms |
| `gpu.software_render` | false, both runs | `software_emulated` false |
| Adapter | NVIDIA GeForce RTX 5080 Laptop GPU, both runs | `driver` "NVIDIA Corporation", `driver_info` "596.36 r596_25" |
| `quit_requested` | absent, both runs | as designed: only the macOS child records it; both records carry `event_loop_returned` true |
| Painted quads | 6, both runs | `native_frame_progress_observed` true, `observed_backend` `windows` |

Evidence, SHA-256 of each file. The raw directories are not committed.

| Run | File | SHA-256 |
| --- | --- | --- |
| 1, `%TEMP%\vfa-win-bootstrap-20261218-171550` | `bootstrap-windows-30296-1797599755992072900.json` | `c909a7ea85e0d1fb45843326edc6bcc30bb8cd6ccaa24519928c6720c3c23fd8` |
| 1 | `bootstrap-windows-30296-1797599755992072900-observation.json` | `60f7ba994c5d9c7764a9a6f4ab6ac0ad7bd45da3789781a5081dfb6e6170ef04` |
| 1 | `bootstrap-windows-30296-1797599755992072900.log` (empty) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| 2, `%TEMP%\vfa-win-bootstrap-20261218-171607` | `bootstrap-windows-8160-1797599768135142700.json` | `950001a6e95d6a5cd1f8d74bd196b24e508100166de0bc2687faedde4da809f7` |
| 2 | `bootstrap-windows-8160-1797599768135142700-observation.json` | `60f7ba994c5d9c7764a9a6f4ab6ac0ad7bd45da3789781a5081dfb6e6170ef04` |
| 2 | `bootstrap-windows-8160-1797599768135142700.log` (empty) | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Build-bound hashes that both result files record, identical in the two runs:

| Field | SHA-256 |
| --- | --- |
| `binary_sha256` | `875c110f5df5690f4fa72cc375fbbf1382baddce7ab3b097d1be9baf30191b6c` |
| `lockfile_sha256` | `f9a775c9bd630756749dd3236436994fbaec95b37036423fda8a889d88bf2a9b` |
| `bootstrap_source_sha256` | `c4a2af0957a4d10055cee1633f9d6f216cb2f13731cc489132d3eb90d1746018` |
| `bridge_source_sha256` | `d3d143cfe4f0258b6b6fde8bca1f45bec7eccf710c21cfbc4db62fa8655f75de` |
| `toolkit_provenance_sha256` | `424e24d10829cfb280360f778dfce927b269929024aac07b32f41f501e0fefa1` |

Each value matches a separate `Get-FileHash` of the test binary,
`Cargo.lock`, `src/lib.rs`, `src/engine_bridge.rs` and
`provenance/toolkit.json`. The two observation files are byte-identical. The
runs differ only in process ID, timestamp and elapsed time, and so in the
result-file hash.

Compared with the `windows-2025` hosted runner:

| Field | `windows-2025` (runs 50278906801, 50285297238) | This host |
| --- | --- | --- |
| `gpu.device` | Microsoft Basic Render Driver (WARP, vendor 0x1414) | NVIDIA GeForce RTX 5080 Laptop GPU |
| `gpu.software_emulated` | false | false |
| `gpu.software_render` | true (run 50285297238) | false |
| Painted quads | 6 (run 50278906801) | 6 |
| `event_loop_returned` | true | true |
| Counts toward GPU rendering | no | yes, as probe evidence |

What the run shows:

- On a real Windows desktop the bootstrap opens a native window and paints on
  the discrete GPU through the hardware driver, twice in a row with identical
  observations. This is the first Windows observation with
  `gpu.software_render` false.
- Not determined: why the RTX 5080 rendered rather than the Radeon 610M (DXGI
  adapter order, the Windows graphics preference or GPUI's own selection). The
  integrated-GPU path stays UNVERIFIED.
- `compositor` is an empty string on Windows; recorded as data, not
  interpreted.
- Outside this probe's limits, as its own `limits` field states: pixels and
  compositor display, AT, IME, clipboard, full application shutdown and
  runtime/process admission. It is one Windows 11 host, not a Windows 10+
  support matrix.

Status: local native probe evidence for Windows hardware rendering; the
"Native jobs, other targets, supply-chain acceptance" row of the 2026-12-10
continuation stays as written until the owner decides; task 8.2 stays
unchecked. (Superseded 2026-12-18 by "Owner decision" below; the wording above
is kept as the record at the time.)

### Owner decision (2026-12-18): Windows 11 reference host

Asked whether this Windows 11 laptop, or Windows Server 2025, counts toward the
"Windows 10+" target in requirements.md, and whether to update the UNVERIFIED
row and the stale text, the owner replied "windows 11 here boii - update the
unverified work". This record reads that reply as choosing this local
Windows 11 host as the Windows reference host for native evidence; the reading
is an interpretation of the reply, not the owner's wording.

On that reading, the two bootstrap runs above are native runtime verification
under R12.5, bootstrap scope only: a real desktop session, not compile-only,
headless-only or WSL; and they render on hardware, not on the WARP software
adapter. This supersedes the status line above and the 2026-12-10 row "Native
jobs, other targets, supply-chain acceptance", which now records what each
later run superseded.

What the decision does not change:

- It is not R12.1 alpha acceptance. That needs native build and rendered-window
  interaction tests on every required OS, beginning with task 7.1's workflow
  scenarios.
- Windows 11 lies inside the "Windows 10+" target in requirements.md; the
  Windows 10 floor itself is not exercised.
- The hosted `windows-2025` results stay probe evidence: they render on WARP.
- Every Windows obligation beyond the bootstrap stays UNVERIFIED. The full list
  is in `evals/windows-unverified.md`.
- Task 8.2 stays unchecked: native jobs for the other targets, Windows headless
  tests in CI and supply-chain acceptance remain.

Rerun at the current lock (2026-12-19, reference host, commit `fe949ca9`):
the bootstrap ran twice with the commands above against Desktop lock
`f8becddc081a40c40b7e8fa7668dea1b5ba3dd72462c59fe73dde94a953cd798` (matches a
separate `Get-FileHash` of `tools/vfa-desktop/Cargo.lock`). Both runs:
`outcome` `PASS`, `child_exit_code` 0, `timed_out` false, 775 ms and 696 ms;
GPU NVIDIA GeForce RTX 5080 Laptop GPU, `software_render` false; 6 painted
quads; `event_loop_returned` true. Recorded hashes, identical in both runs:
`binary_sha256` `3daa0011…`, `bootstrap_source_sha256` `c4a2af09…`,
`bridge_source_sha256` `d3d143cf…`, `toolkit_provenance_sha256` `4c21e030…`.
Evidence: `%TEMP%\vfa-win-bootstrap-20261219-182423` (result
`c25d76c5…`) and `%TEMP%\vfa-win-bootstrap-20261219-182450` (result
`226604b2…`); both observation files hash `60f7ba99…`, as before. Not
committed. This is bootstrap evidence only: a bootstrap probe or a
compile-only job cannot establish native acceptance (R12.1, R12.5, R16.6).
The bridge scenario (`--scenario bridge`) also ran twice at the same lock:
`outcome` `PASS`, `child_exit_code` 0, `timed_out` false, 591 ms and 572 ms
(`%TEMP%\vfa-win-bridge-20261219-182531` and `-182534`; both observation
files hash `9d7b21e0…`). Task 8.2 stays unchecked.


## Container job moved to manual dispatch (2026-12-19)

The `windows-container-feasibility` job now runs only on `workflow_dispatch`.
Its question was settled by the container debug runs above: the binary loads,
then fails with "cannot open windows while headless". Run 50507314317 (job
155843644761, `windows-2025-vs2026` 20261213.340.1) stopped earlier: the
Docker CLI 29.7.2 was present but `docker info` could not reach
`npipe:////./pipe/docker_engine`, so no image was pulled. The same error
appears in 2 of the 5 failed container runs checked; the cause is not known.
The `native-probe` jobs on `windows-2025` and `macos-15` keep running on pull
requests and pushes. Task 8.2 stays unchecked.

## Why the RTX 5080 rendered (2026-12-20)

This settles the "Not determined" item of the local Windows native run above;
the integrated-GPU path itself stays UNVERIFIED.

- GPUI's choice, from the locked source: `get_adapter` in
  `gpui-fast-windows` 0.1.14 `src/directx_devices.rs` (the same file in
  `gpui-pre-windows` 0.3.12) walks `IDXGIFactory::EnumAdapters` from index 0
  on a `CreateDXGIFactory2` factory and keeps the first adapter that creates a
  Direct3D 11 device at feature level 10.1 or higher. It never calls
  `EnumAdapterByGpuPreference`.
- DXGI's order, from Microsoft's `IDXGIFactory::EnumAdapters` reference:
  index 0 is the adapter with the output on which the desktop primary is
  displayed, then other adapters with outputs, then adapters without outputs.
- The host, observed with a read-only probe that makes the same calls
  (`windows` 0.62.2, outside the repository): `EnumAdapters` returns
  0 NVIDIA GeForce RTX 5080 Laptop GPU (2 outputs), 1 AMD Radeon(TM) 610M
  (0 outputs), 2 Microsoft Basic Render Driver (software). By preference,
  `MINIMUM_POWER` puts the 610M first; `UNSPECIFIED` and `HIGH_PERFORMANCE`
  put the RTX 5080 first.
- The current user's `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`
  key, read without change, has no entry for the probe binaries and no
  `DirectXUserGlobalSettings` value, so no Windows graphics preference was in
  play.

So the RTX 5080 rendered because it drives the displays: it is DXGI's
index 0 and accepts the device. On this host the 610M has no output, so
GPUI cannot reach it unless the desktop primary moves to the 610M. Whether a
per-app Windows graphics preference would reorder `EnumAdapters` is not stated
in the page above and was not tried, since that changes a system setting.

### Integrated GPU under a per-app preference (2026-12-20, owner-authorized)

The owner authorized a temporary registry write for this run. A
`GpuPreference=1;` ("power saving") value named for the `native_smoke` test
binary was added under the current user's
`HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, the bootstrap was run,
and the value was removed in a `finally` block; afterwards only the
pre-existing Chrome entry remained. Built with the pinned 1.99.1 compiler;
`lockfile_sha256` `f8becddc…` in both records.

| Field | Baseline (no preference) | With `GpuPreference=1;` |
| --- | --- | --- |
| Exit status | 0 | 0 |
| `gpu.device` | NVIDIA GeForce RTX 5080 Laptop GPU | AMD Radeon(TM) 610M |
| `gpu.driver` / `driver_info` | NVIDIA Corporation / 596.36 r596_25 | AMD Corporation / Unknown Driver |
| `software_emulated` / `software_render` | false / false | false / false |
| `painted_quads` | 6 | 6 |
| `elapsed_ms` | 693 | 798 |

Every other recorded field was identical. So the Windows per-app graphics
preference does reorder what GPUI's `EnumAdapters` walk returns, and the
bootstrap paints on the integrated GPU through its hardware driver. This is
one bootstrap probe on one host, not native acceptance; task 8.2 stays
unchecked. Evidence: `%TEMP%\vfa-gpu-pref-baseline-20261220` and
`%TEMP%\vfa-gpu-pref-powersaving-20261220`, not committed.
