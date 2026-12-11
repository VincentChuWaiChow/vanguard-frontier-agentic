---
name: legal-hr-routing-protocol
description: Use this skill when a Legal or HR matter must be classified and routed to the right specialist agent, when a matter crosses both domains and needs parallel review, or when Legal and HR agents disagree and the conflict must be resolved. It defines routing rules, the overlap handoff matrix, the controlled-handoff communication principles, and the conflict-resolution protocol. It does not give legal or HR advice and never makes a final routing decision binding on a human.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-18"
  category: compliance
  lifecycle: experimental
---

# Legal-HR Routing Protocol

## Purpose
This skill defines how a Legal or HR matter is classified, routed to the right
specialist agent, and coordinated when it crosses both domains. It exists so
agents never work in silos when risk crosses a domain boundary, and so every
handoff is controlled and auditable rather than free-form. It does not give
legal or HR advice; routing is a recommendation that a human owner confirms.

## When to use
- A maestro agent must classify an incoming matter and dispatch it.
- A specialist agent finds a matter has crossed into another domain.
- A matter triggers an escalation gate and must be paused.
- Legal and HR agents reach conflicting recommendations.

## Communication principles
- One accountable human owner per matter. One primary agent per matter.
- Parallel review only when the matter genuinely crosses domains.
- No agent makes a final legal, employment, disciplinary, regulatory,
  settlement, disclosure, or public-communication decision.
- All high-risk cross-domain matters produce a **pause and escalate**
  recommendation unless sufficient documented controls already exist.
- Every handoff uses a `legal-hr-case-capsule`. No free-form agent chatter.
- Every handoff preserves context, uncertainty, evidence quality, and open
  questions, and carries a `do_not_do_list`.
- Every handoff labels privilege sensitivity and privacy sensitivity.
- Every agent defaults to least-privilege access and minimum-necessary data.

## Routing rules

Mixed Legal + HR matters route in parallel, with escalation to human Legal / HR owners explicitly marked.

## Overlap handoff matrix
Fifteen recurring cross-domain scenarios and their agent sets are defined in
[references/handoff-matrix.md](references/handoff-matrix.md). Each row names the
primary agent, the secondary agents, the escalation gate, and the mandatory
`do_not_do` items.

## Conflict-resolution protocol

When Legal and HR agents disagree: freeze irreversible action, preserve evidence, escalate to the accountable human owner, and require human approval before any action.

## References
- [Overlap handoff matrix](references/handoff-matrix.md) — the 15 scenarios,
  agent sets, escalation gates, and do-not-do items.
- [Routing rules](references/routing-rules.md) — Load when choosing the specialist agent for a Legal or HR matter.
- [Conflict-resolution protocol](references/conflict-resolution.md) — Load when Legal and HR agents disagree.

## Security notes
- Routing is a recommendation, never an authorization. The protocol never
  approves, denies, or directs an adverse action.
- A matter is routed on sanitized signals. Never request medical detail,
  government IDs, credentials, or protected-class data to classify a matter.
- When classification is ambiguous, route to a maestro agent and mark the
  matter `unclassified` rather than guessing a specialist.
