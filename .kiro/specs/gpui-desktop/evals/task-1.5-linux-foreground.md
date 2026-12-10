# Task 1.5: Linux-only foreground bridge preparation

## Status of this record (reconciled 2026-12-10)

This is historical, scoped evidence: runs on a WSLg host for the tree published
as `75bc8a1c` (2026-11-29). It is not current native acceptance under R12.1,
R12.2 or R12.5. Since then the Desktop lock, `src/engine_bridge.rs`, `src/lib.rs`,
`provenance/toolkit.json` and several Desktop tests changed (`7e4d95b0` through
`49bc2b3f`, and the lock and provenance again in `8ead01f2`), and so did the
shared engine runtime the bridge drives. The X11 and
Wayland runs below were not repeated against that source, and the hashes they
were checked against describe the `75bc8a1c` tree only. The container that
reconciled this record has Xvfb but no Vulkan driver (`/etc/vulkan/icd.d` is
empty) and no Wayland compositor, so it could not re-run the native probe to a
pass. Tasks 1.4 and 1.5 stay unchecked.

## Scope and authority

The user explicitly approved this preparation after being told that full task
1.4 still lacks macOS ARM64 and Windows evidence. Full tasks 1.4/1.5 remain
unchecked. No installations, dependency/toolchain/lock changes, commits, pushes,
remote CI or guest setup are authorized by this wave.

The user subsequently explicitly authorized committing and pushing this delivered
slice on the feature branch. That publication follow-up does not waive native or
full-task gates, authorize a merge/release, or admit new implementation scope.

The parent owns all edits, Cargo and native display runs. One source-only native
sidecar reviewed the pinned SDK/lifetime contracts and the integrated change.
Serving model/effort remain unverified. The bounded plan and pre-implementation
contract are under `.workflow/ultracode/gpui-linux-foreground-bridge/`.

## Contract defined before implementation

- Reuse the existing persistent engine, typed report request/result/ID, errors,
  cancellation and shutdown tickets; no second domain model or Tokio runtime.
- Retain at most the existing engine request budget of foreground subscriptions;
  completed results and task handles require explicit release. No automatic
  release on dropped views, no detached mutation or observer-loss cleanup claim.
- Await owned runtime-neutral outcomes in `Context::spawn`; synchronously update
  only a weak entity on GPUI foreground, retaining that task in entity state.
- Keep cancellation/shutdown independent of ordinary admission. Reject Busy,
  unknown/released IDs, premature release and stopped hosts honestly.
- A real native Linux probe observes a report, foreground notification, renderer/
  native handle and draw turn, runtime-stopped acknowledgment and an actual
  off-UI host join before normal window removal/event-loop return.
- Keep EngineHost ownership and blocking join outside bridge entities/callbacks;
  dropping a bridge cancels observation, not started work. Only explicit host
  join proves thread exit; stopped tickets alone do not.

## Implementation and boundaries

`EngineBridge` holds only `EngineClient` and bounded subscription state. It exposes
report submission, re-observation, read-only foreground outcomes, explicit
release, cancellation and shutdown requests. Existing engine/runtime code and
both dependency graphs are unchanged. The native probe's real OS owner thread
owns EngineHost from startup through join; a retained foreground task awaits
that owner's completion before normal probe exit.

The normal desktop bootstrap has **not** gained user-facing report/catalog
controls or complete application shutdown handling. The read-only probe uses
explicit compile-time-manifest-relative repository fixtures, never an implicit
CWD source or saved credentials. No journal, process launch, target mutation,
full D10/session identity or wider application/process admission is implemented.

## Verification results at `75bc8a1c` (historical)

| Check | Result | Evidence |
| --- | --- | --- |
| Desktop contracts | PASS | Three bridge, six shared engine and one UI callback test; zero failures/ignored |
| Production build / strict lint | PASS | Locked offline normal binary check and all-target plus explicit-native clippy exit 0 |
| Engine runtime regression | PASS targeted | Ten unit and two integration cases in each TUI feature mode; not a full-suite rerun |
| Real native bridge | PASS scoped | Final X11/Wayland runs exit 0; foreground `ThreadId(1)`, joined owner `ThreadId(2)`; six/ten painted quads |
| Bootstrap regression | PASS scoped | Final X11/Wayland bootstrap scenarios still exit 0 |
| Native failure oracles | PASS negative | Unsupported scenario, wrong host and absent display each exit 1 |
| Frozen graphs / source settlement | PASS | Both normal engine subtrees, 31 boundary mutants, 18 provenance mutants; four final native records match settled source/lock/provenance/executable hashes |
| Static checks / review | PASS scoped | Format, docs, spelling, spec/DAG mutants, unchanged task checkboxes and integrity; source review requests no repair |

The relocated positive bridge test passes from an unrelated working directory
under a temporary space/Unicode path. Removing the actual foreground assignment
in that isolated copy exits 101 at the real state assertion; production remains
unchanged. This rejects an unwired delivery rather than checking labels alone.

Exact commands, exits, final source/lock/executable hashes, structured native
observations and review disposition are in the workflow results and final report.
Raw `*.log` files remain local-only under the repository's existing ignore rules.
Required final gates are Desktop suite/strict explicit-native clippy/fmt, both
engine runtime feature modes, provenance/feature mutants, structural spec checks,
real native backends plus failure oracles, and scoped docs/integrity checks.

## Sources and evidence limits

Context7's tagged [GPUI task guide](https://github.com/longbridge/gpui-kit/blob/v0.9.1/website/docs/task.md)
corroborates retained foreground tasks and weak entity updates. Exact cached
GPUI 0.3.12 `Context::spawn`, synchronous `WeakEntity::update`, Task Drop and test
scheduler code determine the selected APIs. A conflicting tagged example's
await-on-update prose is not followed.

The test executor uses `allow_parking` for the real Tokio host, awaits an engine
completion barrier, then drains foreground tasks. Its simulated background
executor is not off-UI OS-thread proof. The native probe separately records
actual thread identities and join results.
The headless helper synchronously joins its real helper thread outside GPUI
callbacks; those tests alone are not nonblocking-UI shutdown proof. Only the
native successful path provides the separately observed off-foreground join.

Linux runs use the available WSLg renderer; no hardware-acceleration, visible
compositor pixels, accessibility, IME, clipboard, packaging, macOS ARM64 or Windows
acceptance is inferred. Native timeout/error paths are failures, not clean
application-lifecycle or process-cleanup evidence. Full tasks stay unchecked.
