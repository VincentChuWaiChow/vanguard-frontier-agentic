# Final report: shared portable ProgramSpec contracts

Outcome: test-only task 2.1 preparation verified. Full tasks/dependencies remain unchecked.

- Four existing platform-guarded synchronous oracle bodies retain identical Rust tokens. A single finite ProgramSpec.command contract now runs under TUI default/no-default and Desktop without dependencies or production changes.
- Shared targets pass 9 cases in each TUI mode and 4 in Desktop. Existing async executor/gate/tree cases and names remain TUI-only.
- Full regressions: default 1205 passed, no-default 983 passed, Desktop 14 passed; zero failures. Each TUI mode retains one pre-existing ignored MockRunner doctest; Desktop ignores none.
- Isolated space/Unicode relocation passes; wrong helper argv, missing helper and finite 4097-byte capture fail expected semantic oracles. No general streaming or process-tree inference.
- Strict all-target clippy in all consumers/modes, explicit native target clippy, both formats, both normal graphs/31 boundary mutants, spec/DAG checks, docs/spelling and integrity pass. Final npm run validate exits 0.
- Protected production/helper/manifests/locks/frozen inputs remain identical. Secret scanner bytes are unchanged; local password and unrelated .kiro/kiro-agents are preserved.

Initial misses retained: two full-default Node tests could not find already installed Node; both complete modes rerun with child-only PATH correction and pass. Repository validation then exposed a false credential shape in the prior Compose test; user approved only the tuple-check repair, committed separately as 3229ba59. One repair consumed, no further implementation expansion. Verification-only timebox replanned from 30 to 40 minutes before the original cap; no added agents.

Actual team: parent edits/integrates/runs all checks and Git; one inherited source-only agent in two turns. Source review found no blocker. Worker serving model/effort, token usage and monetary savings are unverified; no separate isolation claim.

Permissions: existing Rust 1.99.1 and Node 24.22.1, offline Cargo, scoped local helper/Node fixture executions and host escalation for documented repository validator/Git. No installs, package upgrades, operational applies, cloud actions, merges, releases or manual remote CI dispatch.

Delivery: earlier Compose/bridge are already published through 75bc8a1c. User authorizes normal publication of the focused repair and this verified slice on feature/gpui-desktop-alpha. Exact post-commit remote readback is a parent handoff check, not asserted by this pre-commit snapshot.

Remaining: full 2.1, 1.4/1.5 native dependencies, async executor/tree/cancellation parity, OS descendant ownership, non-Unicode executable execution, timeout/kill-fault cleanup, macOS ARM64 and Windows. No new native GUI/packaging/MSRV proof is claimed. The Intel VM does not close those gates.
