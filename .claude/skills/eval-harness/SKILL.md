---
name: eval-harness
description: Eval-driven development (EDD) framework for AI coding sessions — define capability and regression evals before coding, grade with code-based, model-based, rule, or human graders, and track pass@k and pass^k reliability. Use when defining pass/fail criteria for agent tasks, measuring agent reliability, building regression suites for prompt or agent changes, or benchmarking across model versions.
allowed-tools: Read Write Edit Bash Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-12-10"
  category: ai
  lifecycle: experimental
  execution_tier: local
---

# Eval Harness Skill

A formal evaluation framework for Claude Code sessions, implementing eval-driven
development (EDD): evals are the "unit tests of AI development".

## When to Activate

- Setting up eval-driven development (EDD) for AI-assisted workflows
- Defining pass/fail criteria for Claude Code task completion
- Measuring agent reliability with pass@k metrics
- Creating regression test suites for prompt or agent changes
- Benchmarking agent performance across model versions

## Workflow

1. Define capability and regression evals BEFORE implementation.
2. Implement against the defined evals.
3. Run evals continuously; prefer deterministic code graders over model graders.
4. Report pass@k for capability evals and pass^k for regression evals.
5. Version evals with the code; track regressions with each change.

No `/eval` slash command ships with this skill: run and record each eval
yourself, storing definitions and run history under `.claude/evals/`.

## Safety Rules

- Candidate execution is disabled on every OS because no verified OS containment
  backend is implemented. `gate run`, `runGate`, `runVariant`, direct child
  launch, and the retired effect preload refuse with `gate.isolation_required`.
  Never add a trust flag, caller-supplied executor or wrapper to bypass it.
- Never present static warnings, a capsule receipt, or successful utility tests
  as candidate containment or promotion evidence.
- Replay record mode invokes the registered implementation: register only
  trusted functions.
- Retrospective reports keep task-family/version labels verbatim and digest
  references linkable; review them before sharing.
- Security changes always get human review; never fully automate security checks.
- Never put secrets, credentials, tokens or customer data in evals, fixtures,
  capsules or receipts.

## References

- [Eval Types and Graders](references/eval-types-and-graders.md): load when writing a capability or regression eval or choosing a grader.
- [Reliability Metrics](references/metrics.md): load when setting or reporting pass@k / pass^k targets.
- [Eval Workflow](references/workflow.md): load when running the define, implement, evaluate and report loop.
- [Storage and Worked Example](references/storage-and-example.md): load when laying out `.claude/evals/` or needing a full example.
- [Product Evals](references/product-evals.md): load when unit tests cannot capture behavior quality, or to check eval anti-patterns.
- [Local Framework Utilities](references/local-utilities.md): load before running `scripts/eval-harness.js` (capsule, replay, receipt, retrospective).

`THIRD_PARTY_NOTICE` holds the license for this skill's bundled content.
