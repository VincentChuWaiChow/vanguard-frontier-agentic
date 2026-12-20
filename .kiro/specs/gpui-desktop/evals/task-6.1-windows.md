# Task 6.1 on Windows: scoped preparation (SPEC, blocked before DECISION)

Status: SPEC only. No UI, engine or test code has changed for 6.1. Task 6.1
stays unchecked. This record says what 6.1 needs on Windows and what is ready.
It also names the inputs that only the owner can supply, without which UI edits
cannot start under the task's own criteria.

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
