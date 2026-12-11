---
name: netsuite-routing-protocol
description: Use this skill when a NetSuite matter must be classified and routed to the right specialist agent, when a matter crosses multiple NetSuite domains and needs parallel review, when a live-account mutation intent must be gated, or when specialist agents disagree and the conflict must be resolved. It defines routing rules per matter type, the cross-domain overlap matrix covering finance × developer × identity × integration × analytics × OneWorld × AI-connector × compliance, and the conflict-resolution protocol. Does not give NetSuite or business advice; routing is a recommendation only and never makes a binding routing decision on behalf of a human owner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-09"
  category: platform
  lifecycle: experimental
---

# NetSuite Routing Protocol

## Purpose
This skill defines how a NetSuite matter is classified, routed to the right
specialist agent, and coordinated when it crosses multiple NetSuite domains. It
exists so agents never work in silos when risk crosses a domain boundary, and so
every handoff is controlled and auditable rather than free-form. It does not give
NetSuite or business advice; routing is a recommendation that a human owner
confirms.

## When to use
- The `netsuite-maestro-agent` must classify an incoming NetSuite matter and dispatch it.
- A specialist agent finds a matter has crossed into another NetSuite domain.
- A matter triggers an escalation gate and must be paused.
- Further triggers and the audit log fields are in the reference below.

## When not to use
- The matter is already classified and a specialist agent is actively working it.
- The matter is outside NetSuite scope entirely.
- You need direct live-account mutation handling — that is owned by
  `netsuite-live-org-mutation-guard-agent`, not this routing skill.

## Communication principles
- One accountable human owner per matter. One primary agent per matter.
- Parallel review only when the matter genuinely crosses domains.
- No agent makes a final configuration, deployment, posting, period-close,
  or compliance decision.
- Every high-risk cross-domain matter produces a **pause and escalate**
  recommendation unless sufficient documented controls already exist.
- Every agent defaults to least-privilege access (never the Administrator role)
  and minimum-necessary, sanitized data.

## Routing, overlap and conflict resolution

Detailed routing rules by domain, the overlap matrix and the 10-step conflict resolution are in the reference below; when specialist agents disagree, freeze irreversible action and require human approval before any action.

## Security notes
- Routing is a recommendation, never an authorization. The protocol never
  approves, denies, or directs a deployment, posting, or configuration action.
- A matter is routed on sanitized signals. Never request account credentials,
  tokens, the Administrator role, customer PII, or production account IDs to classify.
- When classification is ambiguous, mark the matter `unclassified` rather than guessing.
- This protocol does not authorize live-account mutations; those route to
  `netsuite-live-org-mutation-guard-agent`.

## Stop conditions
- A live-mutation action is requested — stop and route to netsuite-live-org-mutation-guard-agent.
- Classification requires production account credentials — stop and refuse.
- Matter involves regulated personal data and jurisdiction is unknown — stop and escalate.

## References

- [Routing rules, overlap matrix and conflict resolution](references/routing-rules-and-overlaps.md) — Load when choosing the specialist agent, handling a cross-domain overlap, or resolving a disagreement between agents.
- [Full trigger list and audit log fields](references/triggers-and-audit-log.md) — Load when checking the full list of when to use this skill or filling in an audit log entry.
