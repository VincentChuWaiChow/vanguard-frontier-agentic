# Linux foreground bridge preparation

## Goal

Deliver the user-approved Linux-only task 1.5 foreground bridge preparation.

## Success criteria

Real persistent engine reports reach a weak GPUI entity on its foreground thread; admission/subscriptions remain bounded; cancellation bypasses ordinary saturation; lost views do not claim work cleanup; explicit off-UI host join is observed in the native probe.

## Current context

Linux bootstrap/parity passed previously. Full 1.4 and 1.5 remain unchecked. Current HEAD is the local development Compose commit; preserve unrelated .kiro/kiro-agents and ignored secrets.

## Constraints

No installations, upgrades, dependency/lock changes, commits, pushes, external CI, guest setup or broad UI. Reuse existing engine contracts and report service. Parent owns Cargo/display and all edits.

## Risk level

Medium: async lifetime/foreground and native evidence boundary.

## Approval gates

User explicitly approved Linux-only bridge preparation via async question reply. Scope expansion and a second post-review repair require fresh approval.

## Mode

Delegated: parent implementation; one source-only sidecar and one final review follow-up (two cumulative agent turns). No worker edits or independent Cargo/display operations.

## Work packets

Parent: engine_bridge module/library exposure, bridge contracts and native bridge scenario, task/eval evidence. Sidecar: exact pinned SDK test/lifetime pitfalls, then final review.

## Eval contract

See eval-contract.md; frozen before implementation.

## Integration policy

Own only Desktop bridge/library/tests/native_smoke plus task/eval and this run root. Do not change shared engine behavior unless an actual scope-approved defect blocks integration.

## Verification plan

RED absent bridge/behavior; GREEN foreground report and dropped-view recovery; bounded retention/cancel and stopped-engine negatives. Locked offline Desktop tests/clippy/fmt, explicit native compilation and real X11/Wayland bridge runs; existing engine runtime tests in both feature modes; boundary checker and frozen hashes.

## Completion criteria

Checks proven with exact exits/source hashes, one review integrated. Native absence is UNVERIFIED, never skip-success. Full cross-platform task completion remains pending.

## Limits

30 minutes active implementation/check time; max two sidecar turns and one bounded post-review repair. Downloads/installations forbidden. Replan rather than expand if unmet.
