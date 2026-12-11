---
name: model-registry-refresh
description: "Re-verify and extend catalog/model-registry.json — the fail-closed model-name and reasoning-effort matrix scripts/model-policy.mjs validates against — via delegated Context7-backed research, orchestrator-owned registry edits, and the full validation chain; use when a policy check fails on an unregistered model, a provider ships new models, or the registry has gone stale."
allowed-tools: ["Agent", "Read", "Edit", "Bash"]
---

# Model Registry Refresh

## Doctrine

`catalog/model-registry.json` is the single source of truth `scripts/model-policy.mjs` fails closed
against. Every model name and reasoning-effort value it accepts must trace to official documentation
with a citation — never to memory, never to a plausible-sounding guess at a slug. This skill is the
repeatable workflow for keeping that registry accurate without letting research cost dominate the
orchestrator's context.


## When to run

- `npm run model-policy:check` fails with an error naming a model "not in the verified model
  registry" — the registry is missing a model the policy (or an operator) wants to use.
- A provider (OpenAI, Anthropic, Cursor) ships new models or retires old ones and the catalog
  needs to reflect current reality.

## Step digest

1. Research: Haiku Explore agents return exact slugs and efforts, each claim cited, unconfirmed ones flagged UNVERIFIED.
2. Registry: the orchestrator edits catalog/model-registry.json, bumps last_refreshed.
3. Matrix: a Sonnet writer syncs docs/model-policy-matrix.md to the diff.
4. Verify: gates below, orchestrator reads the diff and commits.

## Step 2 rules (orchestrator-owned)

The orchestrator, not a delegate, edits `catalog/model-registry.json`:
- Bump the registry-level `last_refreshed` date.
- **Never remove a model still referenced by `catalog/model-policy.json`** without first
  migrating the policy rule(s) that reference it to a replacement model — check with
  `npm run model-policy:report` before deleting anything.
- Treat every `UNVERIFIED`-flagged finding from Step 1 as a blocker, not a data point to
  merge as-is — either verify it directly or leave the registry unchanged for that item.

## Step 4 — verify

Run in order, orchestrator-owned:

```bash
npm run model-policy:check          # registry schema + policy resolves against it
npm run validate                    # full gate suite
npm run asset-integrity:write       # LAST — after every other write has settled
```

The orchestrator reviews the full diff (registry, matrix doc, any touched harness projections)
and is the only one who commits. A delegate's self-report that research or writing is "done" is
not verification — read the diff and run the gates yourself before accepting.

## Delegation defaults

Haiku researches (Step 1), Sonnet writes the matrix (Step 3), the orchestrator edits the
registry and commits; full split in [Matrix sync](references/matrix-sync.md).

## References

- [Research delegation](references/research-delegation.md): load when running Step 1.
- [Registry edit rules](references/registry-edit-rules.md): load when editing the registry or checking extra triggers.
- [Matrix sync](references/matrix-sync.md): load when running Step 3.
