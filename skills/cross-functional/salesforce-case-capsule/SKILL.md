---
name: salesforce-case-capsule
description: 'Use this skill when a Salesforce specialist agent must hand a matter to another agent and the context, uncertainty, evidence quality, privilege posture, and privacy posture must survive the handoff intact. Defines the shared salesforce-case-capsule — a controlled, auditable exchange record with redacted identifiers, risk labels, privilege and privacy labels, a decision-owner field, and an explicit do-not-do list. Trigger phrases: "create a handoff capsule for this Salesforce matter", "structure this Salesforce handoff", "prepare a Salesforce case capsule". Do not use when you only need to classify a matter (use salesforce-routing-protocol), when you need to assess live-mutation risk (use salesforce-live-change-approval-protocol), or when you need to escalate a data exposure event (use salesforce-data-exposure-escalation-protocol). Does not give Salesforce or business advice and does not authorize any action.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: platform
  lifecycle: experimental
---

# Salesforce Case Capsule

## Purpose
This skill defines the **salesforce-case-capsule** — the single structured
record that Salesforce specialist agents exchange when a matter crosses an agent
boundary. The capsule exists so that no agent works in a silo, no context is
lost in a handoff, and every cross-domain exchange is auditable. It is a data
contract, not a decision: a capsule never approves, denies, or directs an
action. It carries facts, uncertainty, risk posture, and an explicit decision
owner.

## When to use
- A maestro agent routes a Salesforce matter to one or more specialist agents.
- A specialist agent escalates a matter that has crossed into another domain.
- Any matter touches multiple Salesforce risk domains and must be reviewed
  in parallel.
- A matter must be paused and escalated to a human owner.

## When not to use
- You only need to classify a matter — use `salesforce-routing-protocol`.
- A live org mutation is being proposed — use `salesforce-live-change-approval-protocol`.
- A data exposure event has been triggered — use `salesforce-data-exposure-escalation-protocol`.
- The handoff is within the same agent session without domain crossing.

## Safety

- Never authorize action: a capsule is a minimum-necessary record, and any directive to deploy, configure or modify production is a defect.
- Never request or carry secrets, credentials, tokens, PII, privileged email, legal hold or medical data; replace org and user IDs with placeholders.
- Stop and refuse or escalate when `do_not_do_list` or `decision_owner` is missing, privacy posture is unknown, or production credentials or PII would be carried.
- Regulated-Data privacy or a fired escalation gate requires `escalation_required` and human review before any downstream agent acts.
- Full wording: [Safety rules](references/safety-rules.md).

## Workflow digest

1. Classify the matter and assign `matter_id`, `matter_type`, `risk_rating`.
2. Name `decision_owner`, `primary_agent`, `receiving_agent`, then fill evidence, risk and sensitivity fields.
3. Populate a non-empty `do_not_do_list`, set escalation fields and `recommended_next_action`, then output the capsule.

## References

- [Core rules and payload](references/core-rules.md) — Load when building or validating a capsule (required inputs, MUST rules, evidence and output expectations).
- [Capsule field set](references/capsule-fields.md) — Load when populating, checking or reading any capsule field or the audit log fields.
- [Workflow and handoff](references/workflow-and-handoff.md) — Load when following the full ten-step procedure or choosing the receiving skill and required handoff fields.
- [Safety rules](references/safety-rules.md) — Load always, before creating, sending or acting on a capsule.
