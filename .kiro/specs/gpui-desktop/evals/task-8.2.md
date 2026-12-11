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
| Native jobs, other targets, supply-chain acceptance | UNVERIFIED | No macOS, Windows, X11 or Wayland job; compile-only and headless-only evidence for Linux x64 (R12.5) |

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
