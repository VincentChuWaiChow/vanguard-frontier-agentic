# Workflow templates

Load when: planning a multi-step task (recon sweep, spec-driven change, gate run) or running the gate suite.

Three shapes cover most multi-step tasks here. Reach for one before inventing a bespoke plan.
For large work, `.claude/workflows/agentic-delegation.js` runs the same doctrine as an
executable `Workflow` (see `.claude/workflows/README.md`).

## Recon sweep

Parallel `Explore` agents on `model: "haiku"`, one narrow question each, one area of the tree
each, all launched in the same message so they run concurrently. Every finding carries a
`file:line` citation. Use this when you do not yet know where something lives. It is
read-only: no edits, no commits. If a sweep comes back thin or off-target, tighten the prompt
and re-run it.

## Spec-driven change

The orchestrator writes the spec first: exact paths, the shape of the change, the conventions
to mirror, and checkable acceptance criteria.

- **Code:** the orchestrator implements on Opus 5.5. When several edits are independent,
  split them across `opus` subagents, one spec each, with disjoint file lists.
- **Prose:** hand the spec verbatim to a `sonnet` subagent. A one-line summary of a spec
  produces a one-line-quality result.

Either way, the orchestrator reads the whole diff before running any gate, then verifies as
above. Delegates touch exactly the files their spec lists and never commit.

## Gate run

A `haiku` subagent, with no effort level, runs the suite and reports pass or fail with raw
failure output verbatim, not a paraphrase like "some tests failed". The orchestrator needs the
actual error to decide the next move.

Order matters because `npm run validate` includes the asset-integrity check. The orchestrator
runs the generators its change needs first. The gate run then refreshes the manifest with
`npm run asset-integrity:write`, on its own, as the last write. Only then does it run the
checks: `npm run validate`, `npm run lint:spell`, and `npx markdownlint-cli2`, plus
`cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` when
`tools/vfa-tui` or `tools/vfa-engine` changed. Run it the other way round and `validate` fails on the stale
manifest before the refresh ever happens. The only file a gate run may write is
`catalog/asset-integrity.json`, and it never commits.
