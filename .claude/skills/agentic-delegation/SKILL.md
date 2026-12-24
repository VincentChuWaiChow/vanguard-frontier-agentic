---
name: agentic-delegation
description: "Plan who does each step of a task in this repo, on which model, at which effort: Haiku or Sonnet subagents for search, recon, and log-reading; code edits on Opus 5.5; start at medium effort and escalate on evidence (high, then xhigh, then Fable 5.1 for one stuck task); the orchestrator keeps design, security-sensitive edits, verification, and the commit. Use at the start of any task that spans more than one file or needs research or CI-log triage, whenever a fix keeps failing at the current effort, and whenever you are about to spawn a subagent or pick a model or effort level — even if nobody says 'delegate'."
allowed-tools: ["Agent", "TaskCreate", "TaskUpdate"]
---

# Agentic Delegation

The orchestrator's context window is the scarcest resource in a session. Every file dump,
log tail, and grep result read directly is context that can no longer hold the plan, the
spec, or the diff under review. Delegation exists to keep that window for judgment.

## Route each step by the kind of work

| Work | Who does it | Model | Effort |
| --- | --- | --- | --- |
| Search, recon, mapping call sites, "where does X live" | subagent (`Explore`) | `haiku`; `sonnet` when interpreting what it finds takes judgment | none on Haiku |
| Reading CI or gate logs, running the gate suite | subagent | `haiku` or `sonnet` | none on Haiku |
| Bulk prose: docs pages, guides, templates, against an exact spec | subagent | `sonnet` | session level |
| Code edits: scripts, tests, generators, gates, workflow code, Rust | orchestrator, or `opus` subagents for independent parallel edits | Opus 5.5 | session level |
| Architecture, schema shapes, security-sensitive and load-bearing edits | orchestrator only | Opus 5.5 | session level |
| Verification of delegate output, and the commit | orchestrator only | Opus 5.5 | session level |
| One task that `high` has failed twice in the same way | orchestrator, after switching model | Fable 5.1 | then switch back |

## Name the model on every delegate call

Pass `model` on every subagent call: built-in `Explore` inherits the session model, so an
`Explore` call without `model: "haiku"` runs recon on Opus 5.5. Detail: [Model naming](references/model-naming.md).

## Effort: start at medium, escalate on evidence

1. Add a check the model can run (test, gate, probe) before touching effort.
2. `medium` stalls: go to `high`.
3. `high` falls short: `xhigh`.
4. `high` fails identically twice: Fable 5.1 for that one task, then back to Opus 5.5 at `medium`.
5. `max` for one hard task only. Change effort or model at a break; Haiku takes no effort level.

## What the orchestrator keeps

- Architecture and design decisions: schema shapes, scope boundaries, precedence rules.
- Security-sensitive code: auth, secrets handling, trust-boundary logic.
- Surgical edits to load-bearing logic: validation gates, schemas, catalog generators.
- Final verification and the commit itself.

Haiku never orchestrates; it explores and runs gates. If Sonnet orchestrates instead of Opus
5.5, run it at `high` effort at minimum. Planning quality degrades below that, and a weak
plan wastes every delegate downstream.

## Delegate do-NOT list

- **A "do NOT" list**: files not to touch and commands not to run. By default that means no
  `npm run validate`, no `cargo test`, and never `git commit`. Delegates write files; only
  the orchestrator commits.

## Verify before accepting

A delegate's self-report is a lead, not evidence. Read the diff in full, then run the gates
relevant to the touched files (`npm run validate`, `cargo test` in `tools` for `vfa-tui`/`vfa-engine`,
`npx markdownlint-cli2`, `npm run lint:spell`). Treat a green gate as necessary, not sufficient. Also
run one positive probe (the thing now works) and one negative probe (bad input now fails with
the right message).

## References

- [Routing rationale](references/routing-rationale.md): load when you need the reasoning behind the table.
- [Model naming](references/model-naming.md): load when spawning any subagent.
- [Effort ladder](references/effort-ladder.md): load when escalating or changing effort.
- [Delegate brief](references/delegate-brief.md): load when writing a delegate prompt.
- [Session hygiene](references/session-hygiene.md): load when a session runs long.
- [Workflow templates](references/workflow-templates.md): load when planning a multi-step task or gate run.
