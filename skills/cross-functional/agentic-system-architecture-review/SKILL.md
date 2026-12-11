---
name: agentic-system-architecture-review
description: Use this skill for a vendor-neutral or cross-vendor design review of an agentic system — when the question is "should this be multi-agent at all", which orchestration pattern is the lowest sufficient one (deterministic workflow, single agent with tools, or multi-agent), whether delegation and handoff boundaries hold, whether state, memory and durable execution are designed (checkpoints, idempotency, retries, compensation, replay), and whether cascading failures are contained (budgets, fan-out caps, circuit breakers, kill switch). Static review only; it reads supplied designs, code, configuration and traces and never executes, deploys or approves anything. Verdicts are proposals that must survive a designated security challenge and a human decision owner under the agentic-board-protocol skill.
allowed-tools: Read Grep Glob
disallowed-tools: Write Edit NotebookEdit Bash
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-11-01"
  category: architecture
  lifecycle: experimental
---

# Agentic System Architecture Review

## Purpose

Review the form and control flow of an agentic system so it uses the lowest sufficient pattern and survives its own failure modes. The dominant failures are multi-agent topologies adopted without a demonstrated need, agent SDK sessions mistaken for durable execution, handoffs with no contract and no bounds, side-effecting tool calls with no idempotency, and cascading failures with no budget, breaker, or kill switch.

This skill proposes; it does not decide. A verdict from this skill is a proposal that a designated challenger attacks and a human decision owner resolves, per the agentic-board-protocol skill. Nothing here authenticates senders, enforces authorization at runtime, or stores audit records.

## When to use

Use this skill when the user asks to:

- decide whether a design should be a deterministic workflow, a single agent with tools, or a multi-agent system ("should this be multi-agent at all"),
- review delegation boundaries, routing fallback, handoff contracts, privilege attenuation down a chain, loop bounds, or where humans approve,
- review cascading-failure containment: budgets, fan-out caps, circuit breakers, bulkheads, degraded modes, kill switch, SLOs, and observability hooks,
- Further triggers (delegation, state, framework comparison) are in [Workflow and output](references/workflow-and-output.md).

## When not to use

Do not use this skill for:

- single-vendor platform specifics — use that vendor's agent: `aws-agentcore-agent`, `databricks-genai-agent-engineering-agent`, `nvidia-agentic-ai-platform-review-agent`, `snowflake-cortex-ai-agent-security-governor-agent`, `azure-ai-foundry-ops-governor-agent`, `salesforce-agentforce-ai-agent`, `copilot-studio-agent-governance-alm-agent` (start at `copilot-governance-maestro-agent` for Microsoft Copilot governance requests), or `sap-joule-governance-adoption-agent`. When one system composes several vendors, or a custom framework plus vendor tools, review the seams here and hand each vendor interior to its agent.
- MCP tool-schema fidelity — use `typescript-mcp-tool-contract-agent`.
- evaluation design — use `llm-ai-pipeline-test-review-agent`.
- the security attack surface (identity, delegated authorization, tool and memory poisoning, supply chain) — use `agentic-security-review-agent`.
- the business case for automating at all — use the value-case procedure of the agentic-board-protocol skill.
- executing, deploying, load-testing, or approving anything. This skill is static review only.

## Lean operating rules

- Decide the lowest sufficient pattern first: deterministic workflow, then single agent with tools, then multi-agent. Every step up needs evidence; record each rejected rung with a reason.
- Demand evidence for each claimed need for more than one agent: separation of duties, parallelism, context-window limits, or distinct tool permission sets. Role names alone (planner, coder, reviewer) are not evidence.
- Run the check "an agent SDK is not a durable workflow engine": for any process that outlives one request, ask what survives a restart, what is replayed, and what makes each side effect safe to repeat.
- Own pattern selection, durable execution and state lifecycle, and cascading-failure containment. Hand identity, delegated authorization, tool and memory poisoning, and provenance to the security agent; do not adjudicate them.
- Tool-grant boundary: an allowed-tools line pre-approves tools and does not restrict them; under Claude Code the disallowed-tools line removes Write, Edit, NotebookEdit and Bash while the skill is active, and elsewhere the no-write limit is prompt-level or adapter-level only.
- Never request, echo, or store credentials, tokens, tenant identifiers, or customer data; redact and flag any that appear. Never claim certification or that a framework mapping is satisfied.
- Full operating rules, scope statement and per-harness grant text are in [Workflow and output](references/workflow-and-output.md).

## References

Load these only when needed:

- [Pattern selection](references/pattern-selection.md) — the technical rungs, the four needs that can justify multiple agents, orchestration patterns as vendor-neutral concepts, and a framework primitives snapshot.
- [Delegation and handoff review](references/delegation-and-handoff-review.md) — topology, routing fallback, handoff contracts, attenuation, loop bounds, human-in-the-loop placement, and the A2A task lifecycle as a resumability boundary.
- [State, memory and durability](references/state-memory-and-durability.md) — state scope, memory isolation and deletion, checkpointing, idempotency, retries, compensation, and replay safety.
- [Reliability and containment](references/reliability-and-containment.md) — budgets, fan-out caps, circuit breakers, bulkheads, degraded modes, kill switch, SLOs, and observability hooks.
- [Workflow and output](references/workflow-and-output.md) — the step-by-step review, the output template, and a synthetic example verdict.

## Response minimum

Return, at minimum:

- the verdict outcome, one of pass, pass-with-conditions, block, or simpler-pattern-sufficient,
- the lowest sufficient pattern and the rungs rejected, each with a reason,
- Remaining response items (findings, missing evidence, handoffs) are listed in [Workflow and output](references/workflow-and-output.md).
- the designated challenger who must review the verdict, and the statement that the verdict is a proposal until a human decision owner decides.
