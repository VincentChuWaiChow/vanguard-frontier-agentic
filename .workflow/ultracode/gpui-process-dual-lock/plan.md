# Portable process contracts under both locks

## Goal
Continue the already admitted task 2.1 preparation by sharing std-only ProgramSpec/helper contracts under TUI and Desktop lock graphs. No full task dependency or OS ownership claim.

## Success criteria
Identical independent argv/cwd/explicit-environment/invalid-encoding contracts and finite joined std helper run in both TUI feature modes and Desktop, without Tokio/dependency additions or duplicated expectations.

## Current context
Linux foreground preparation is complete and being independently committed/pushed per the latest user request. Full 1.4/1.5/2.1 stay unchecked; unrelated work and local secrets remain untouched.

## Constraints
No installation, upgrades, normal engine/launcher behavior changes, subprocess ownership redesign, action helpers outside disposable regression fixtures, broad UI, global configuration or remote CI dispatch. Only source-known controlled finite fixture executions. Keep all frozen design/requirements/manifests/locks unchanged.

## Risk level
Medium: controlled child lifetime and test portability.

## Approval gates
The user requested continuing the task plan and Git commit/push. This continues the explicitly admitted portable process/helper preparation; if discovery requires new production behavior or dependencies, stop and ask before expanding.

## Mode
Delegated: parent owns critical-path implementation, all Cargo, Git/network and evidence. One read-only admission/test-source sidecar, then one final review follow-up. Two cumulative agent turns maximum; no worker edits or fanout.

## Work packets
Parent first publishes completed Compose/bridge scope after exact staged audit. Sidecar discovers shared std-only tests and flags admission limits. Parent extracts/reuses contracts, verifies, commits and pushes only this delivered slice.

## Eval contract
See eval-contract.md. Shared contract source must accept explicit helper source/artifact roots; no hidden CWD fallback, compiler installation, marker execution or adapter-specific weakened expectations.

## Integration policy
Scope: TUI process_contracts/support, Desktop process_contracts wrapper, task/eval evidence and this run root. Do not change public engine APIs, manifests/locks or unrelated .kiro/kiro-agents. Protect pre-existing local environment files.

## Verification plan
Capture missing shared-wrapper RED; existing TUI baseline; real tests in both TUI modes and Desktop lock; invalid/launch-failure/missing-helper/argv-mutant oracles; clippy/fmt; existing Desktop bridge regression; feature/spec/doc/integrity checks; source review and exact staged/remote verification.

## Completion criteria
Only scoped shared preparation verified with exact commands/exits and source identities; full tasks unchecked. Commit/push completed scopes without force or unrelated files, and verify remote branch equals local HEAD.

## Limits
30 minutes active work, one implementation wave plus one review wave, at most two sidecar turns and one bounded review repair. Replan if unsupported or blocked.

## Approved bounded validation repair

The user explicitly approved changing only the prior Compose blank-variable assertion into name/separator/empty-value tuple checks. The secret scanner and real local password remain untouched. This consumes the one bounded repair; further expansion requires replanning.

## Verification-only timebox replan

Before reaching the initial timebox, extend the cap to 40 minutes solely for complete regression reruns after resolving the existing Node PATH omission. No implementation, permissions, agent turns or dependencies are added. Preserve the initial failed command and all original test counts/cases; no test-thread/property-case reduction. The approved Compose-only source repair remains the sole repair.
