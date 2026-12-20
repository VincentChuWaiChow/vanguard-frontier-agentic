# Task 6.1 on Windows: scoped preparation

Status: scoped preparation implemented and tested on Windows (see "Decision",
"Implementation" and "Evidence" at the end). Task 6.1 stays unchecked: its
dependencies 1.4, 1.5, 2.6, 3.1 and 4.7 are unchecked, native keyboard,
pointer and AT checks have not run, and macOS and native Linux are not
verified. The sections up to "Owner answers" are the original SPEC record,
kept as written.

## Authority

The Windows-first owner ruling (tasks.md, 2026-12-20) authorizes scoped
preparation of 6.1, then 6.2, then 6.3, once the Windows contracts of 2.6 and
4.7 pass. Each task stays subject to its applicable dependencies. Acceptance
criteria and dependencies are unchanged.

## What 6.1 requires (tasks.md, unchanged)

- Paths: `tools/vfa-desktop/src/app.rs`, `tools/vfa-desktop/src/checkout_picker.rs`,
  `tools/vfa-desktop/tests/ui/context.rs`, and parent-approved Desktop-local
  product/surface context artifacts if absent.
- Requirements R1.1-R1.6, R12.4, R15.1, R15.7; design D2, D3, D4; verification
  V3, V8, V11; checks C4, C5.
- Positive, first clause: "Resolve Impeccable context/visual direction and
  craft-floor prerequisites before UI edits without inventing facts."

## Dependency state on Windows

| Dependency | Checkbox | Windows-applicable state |
| --- | --- | --- |
| 1.4 GPUI bootstrap and native entry points | unchecked | Bootstrap window and `native_smoke` run on Windows |
| 1.5 Persistent host and foreground bridge | unchecked | `EngineBridge` and the bridge scenario pass on Windows |
| 2.6 Lifecycle races and native barrier | unchecked | Windows contracts done (`task-2.6-windows.md`); macOS deferred |
| 3.1 Source identity and snapshots | unchecked | Engine preparation READY FOR REVIEW (`task-3.1.md`); no Desktop wiring |
| 4.1 Private profile paths and ownership | checked | Done |
| 4.7 Real worker cancellation and shutdown | unchecked | Windows increments 1-3 done (`task-4.7-windows.md`); macOS and Linux native deferred |

## Blocked: owner inputs needed before any UI edit

1. Product and surface context. No Desktop-local product, audience or
   surface-context artifact exists in this repository. Task 6.1 allows one to
   be added only with parent approval. Writing one here would invent facts.
2. Visual direction and craft floor. `tasks-review.md` records that no
   product or visual implementation was found when Impeccable context setup
   ran. No approved visual direction exists for the native shell.
3. Impeccable capability. The `impeccable` skill is not installed in the
   harness running this session. `evals.md` requires an unavailable skill to
   fail explicitly, never to be skipped or substituted.

Until the owner supplies or approves 1 and 2, and 3 is available or the owner
rules otherwise, `app.rs`, `checkout_picker.rs` and `tests/ui/context.rs`
stay unwritten. Tasks 6.2 and 6.3 depend on 6.1 (6.3 through 6.2) and are
not started. 6.3 also depends on 3.2, which is unchecked; only its engine
preparation is done.

## Owner answers (2026-12-20)

- Items 1 and 2: "Draft for approval". A draft built only from repository
  facts is in `tools/vfa-desktop/design/product-context.md`, marked DRAFT
  and not approved. Every statement cites its source, and whatever the
  repository does not settle (brand, typography, density, tone, shell
  layout) is listed as an open decision instead of being invented. Nothing
  has been built from it.
- Item 3: "You install it". The owner installs the `impeccable` skill. I
  checked for it after the answer, under the user and project skill and
  agent folders, and did not find it. It stays an explicit blocker; it is
  not skipped or substituted.

Update (same day): the owner installed the skill (version 0.1.51, user
scope). Its context loader found no PRODUCT.md and no visual
implementation. In `/impeccable init`, the owner chose:
- a Desktop-local file, `tools/vfa-desktop/PRODUCT.md`;
- the platform value `web`, with a note that the app is native GPUI and that
  Impeccable's web detector, live mode and edit hook do not apply;
- the drafted product facts, confirmed as written.
PRODUCT.md holds product truth only. The visual constraints, the craft floor
and the six open decisions in `design/product-context.md` are still a draft
awaiting approval. Impeccable's next step, a visual direction for the shell
(new-work), has not started. 6.1 stays unchecked, and no UI has been built.

Update (same day): the owner approved the draft's constraints and craft floor
and answered all six open decisions. These are recorded under "Owner decisions"
in `tools/vfa-desktop/design/product-context.md`: Kit defaults plus one
unnamed accent (Kit's theme primary until named), compact density, plain and
factual tone, a top context bar with a left sidebar, and Impeccable as
advisory only. The visual blocker is cleared. 6.1 stays unchecked: its
dependencies 1.4, 1.5, 2.6, 3.1 and 4.7 are themselves unchecked, so any 6.1
work is scoped preparation under the Windows-first ruling.

## Ready without those inputs (engine side, no new code)

- R1.1 and R1.3 (offer selection, `UNAVAILABLE` with a corrective action):
  the engine's 3.1 session resolves an exact checkout independently of the
  working directory, with no parent traversal or fallback (`task-3.1.md`).
- R1.4 and R1.5 (invalidate on switch, drop stale results): the engine
  carries source and request generations, and the 3.2 preparation rejects
  stale results. The Desktop has no consumer of either yet.
- R1.6 (no source replacement while an operation is nonterminal): request
  phases, including `QUEUED` and `CANCELLING`, are readable through
  `EngineBridge::phase`.
- R15.1 and R15.7 (no helper, network or target write at browse; no implicit
  telemetry or downloads): the bootstrap starts no helper and no network. The
  bridge launches processes only through an explicit `start_process`.

## Next step

The owner rules on blocked items 1 to 3. After that comes the DECISION record
for 6.1, then implementation with the RED and GREEN evidence the Windows-first
ruling requires.

## Decision (2026-12-20)

- Where the session lives. The engine's own `SourceSession` holds the
  checkout identity, marker validation, epochs and the nonterminal-operation
  guard. The Desktop holds one session behind a mutex and runs each load on
  GPUI's background executor, never on the UI thread. The runtime host gains no
  `SelectCheckout` command in this task: engine runtime changes are outside
  6.1's paths, and design D3 marks its command list as a sketch, not compiled
  symbols. Catalog loading is synchronous file reading, not the subprocess or
  persistence work that D3 places in the Tokio host.
- One load at a time. While a load runs, the picker controls are disabled and
  any other load request is refused with plain text. A queued second load could
  otherwise leave the engine holding a checkout other than the one the
  operator asked for last. That is the 6.1 form of "obsolete results cannot
  repopulate a switched context". Per-request tags for searches and refreshes
  belong to 6.3.
- A failed change keeps the context. A refused `select` never replaces the
  engine's snapshot, so the shell shows `UNAVAILABLE` for the attempted path and
  names the checkout that stays loaded.
- Saved source. `DesktopApp::new` validates a saved path exactly as a fresh
  selection is validated. No store of saved paths exists yet: the profile
  declares `preferences.json`, but nothing reads or writes it. The binary
  therefore starts unselected (R1.1). Persisting the selection belongs to the
  preferences work (6.8, 6.9) and is not done here.
- Operations. `register_operation` and `transition_operation` pass through to
  the engine session. No 6.1 surface starts an operation yet, so tests drive the
  lock directly.

## Implementation

- `tools/vfa-desktop/src/checkout_picker.rs`: the fixed status words, a
  mapping from collection status, one status word for a loaded context,
  `PickerState`, and plain failure text. A relative path is refused with "the
  launch folder is never used".
- `tools/vfa-desktop/src/app.rs`: the shell, laid out as the owner decided.
  - Context bar: label, canonical path, status word, path field, "Load path",
    and "Choose folder…" as the one primary-accent button, which opens the
    native folder dialog only on that click.
  - Left sidebar: one current surface, Catalog.
  - Main area: a scrollable notice plus the loaded identity, revision and six
    collection rows with counts and status words.
  - Every control has a stable ID and an accessible name. The path field
    holds focus at launch.
- `tools/vfa-desktop/src/lib.rs`: `run()` opens the shell instead of the
  bootstrap probe, and follows the OS light or dark appearance after Kit's
  init forces light. `open_bootstrap` stays for the existing probes.
- `tools/vfa-desktop/tests/ui/context.rs`, registered from `tests/ui.rs`:
  eight headless tests.
- `tools/vfa-desktop/tests/native_smoke.rs`: a new `shell` scenario, for x11,
  wayland and windows. The README documents it.

## Evidence (Windows 11 reference host, Desktop lock `f8becddc...`)

- Headless (Kit harness, real engine loads on real temporary files, a path
  with spaces and non-ASCII text). All 9 `ui` tests pass; the Desktop suite
  passes (bridge 8, engine_contracts 7, process_contracts 5, ui 9). The tests
  cover:
  - launch with no saved checkout: `NOT_CONFIGURED`, the picker text, no
    dialog opened and nothing loaded;
  - keyboard only: the path field is focused at launch, typing and Enter load
    the canonical checkout as `CURRENT` with collection counts, and Tab and
    Shift-Tab move through the actions;
  - pointer only: the click opens a directories-only, single-folder dialog,
    and the chosen folder loads;
  - a saved checkout loads, and a missing saved one is `UNAVAILABLE` with the
    corrective action enabled;
  - a relative path and a folder without the markers are `UNAVAILABLE`;
  - switching gives a new epoch at the new path, and a failed switch keeps the
    loaded context;
  - a dialog answer that arrives during a load is refused;
  - a nonterminal operation disables both actions and blocks typing and
    replacement through `QUEUED`, `RUNNING` and `CANCELLING`, until a terminal
    status unlocks it.
- Kit gap, recorded as is: Kit 0.9.1 does not expose a disabled flag on an
  `Input`'s accessibility snapshot. The lock on the path field is proven by its
  effect, typed text not arriving. Native AT must check what a screen reader is
  told.
- Mutants, each reverted after its run:
  - letting a second load start during a load fails the one-load test;
  - a choose button that is never disabled fails two tests;
  - dropping the kept context on a failed switch fails the switch test, and
    also fails the native shell scenario (`loaded_context_kept is false`);
  - not focusing the path field at launch fails the keyboard test, observed
    while the tests were written.
- Native: `native_smoke --scenario shell --backend windows` PASS 3 of 3 on the
  RTX 5080 laptop GPU (hardware render, 28 painted quads). Each run shows the
  saved checkout `CURRENT` at its canonical path, then the missing checkout
  `UNAVAILABLE` with the loaded context kept. The scenario fails closed on
  wrong-host backends (x11, macos). Evidence was written to
  `%TEMP%\vfa-shell-final-<stamp>` and is not committed.
- Gates: Desktop fmt, check, both clippy runs and the tests pass.
  `check_bootstrap.py --self-test` passes, so the normal production graph
  still excludes test support. `validate:gpui-ci` and `verify.py --design
  --tasks` pass.

## Still unverified

- Native keyboard, pointer and native folder-dialog interaction; native AT
  names, roles and states; 200% scale in a real window (R13.6); light and dark
  readability by inspection. The headless tests are not native evidence.
- Engine-level proof of R15.1/R15.7 during browse comes from the engine
  (selection never invokes helpers). This task added no network, helper,
  download or write path. No in-process network census was run.
- macOS and native Linux: not run. WSL is not native Linux.
