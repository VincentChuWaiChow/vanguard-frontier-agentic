# Shared portable process test contract

- Producer: tests/support shared std-only contract source plus the existing controlled helper, without production test backdoors.
- Consumers: TUI default/no-default wrappers and Desktop wrapper under their existing separate lock graphs.
- Shape: shared case entrypoints take explicit helper source and disposable artifact root. Existing ProgramSpec remains authoritative.
- Semantics: literal native argv, canonical cwd, explicitly selected environment only, native bytes preserved for spawn but rejected for JSON when unrepresentable, finite nonzero exit and parent-observed reaping.
- Lifetime: own direct children through wait even on a failed observation; no process-tree cancellation/cleanup or publication package validity inferred merely from root exit.
- Compatibility: no new dependencies, package targets, fixture semantics, manifests, locks or frozen approved requirements/design changes.
- Checks: common cases actually execute under both consumers and TUI modes; broken argv/missing helper cases fail; no compile-only parity claim.
- Blockers: required production/runtime changes, implicit installs, unbounded helpers, lost children, CWD-root fallback, duplicated contradictory oracles, or false native/full-task completion.
