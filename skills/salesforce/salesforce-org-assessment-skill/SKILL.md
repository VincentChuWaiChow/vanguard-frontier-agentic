---
name: salesforce-org-assessment-skill
description: 'Use this skill when a Salesforce org''s overall posture must be assessed from sanitized exports — covering the object model, automation inventory, permission topology, integration map, and technical debt indicators. Produces a risk register and remediation backlog. Trigger phrases: "assess this Salesforce org", "review org health", "generate a risk register for this org", "what is the technical debt in this org", "review this metadata export for posture". Do not use when you need to review a single metadata type in depth (use salesforce-metadata-review-skill), when you need to review only permissions (use salesforce-permission-model-review-skill), or when a live production change is being proposed (use salesforce-live-change-approval-protocol). Works from sanitized exports only; never requests live org credentials or direct API access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: platform
  lifecycle: experimental
---

# Salesforce Org Assessment Skill

## Purpose
This skill provides a structured workflow for assessing a Salesforce org's
overall posture from sanitized metadata exports. It produces a risk register
and remediation backlog covering the object model, automation inventory,
permission topology, integration map, and technical debt indicators. It does
not access live orgs, request credentials, or authorize changes.

## When to use
- An org is being evaluated for acquisition, merger, or re-platforming.
- A new technical lead needs a structured health baseline.
- A security or compliance review requires a documented posture assessment.
- A risk register must be produced before a major release or migration.

## When not to use
- Single metadata type deep-dive — use `salesforce-metadata-review-skill`.
- Permission-only review — use `salesforce-permission-model-review-skill`.
- Live production change proposal — use `salesforce-live-change-approval-protocol`.
- Automation-only review — use `salesforce-flow-automation-review-skill`.


## Workflow

1. Confirm the minimum payload: sanitized exports, environment type, business context.
2. Review the object model, automation inventory, permission topology, integration map and technical debt.
3. Build the risk register, then the ordered remediation backlog.
4. Emit the assessment; hand off per the handoff rules.

## Safety and Security Boundaries

- Read-only static review; never request live org access, credentials or API tokens.
- Sanitized, schema-level inputs only; refuse any input containing credentials or record-level data.
- Never request secrets, OAuth tokens, session IDs, MFA seeds or customer PII; use placeholders for org and user IDs.
- Stop on live credentials or PII; stop and invoke salesforce-case-capsule if a production escalation gate fires.
- Risk register is advisory; remediation requires human authorization.
- Escalate regulated-vertical findings to qualified compliance counsel; do not share org topology externally.

## References

- [Minimum payload and workflow](references/workflow.md) - Load when: running an assessment.
- [Output format and handoff](references/response-contract.md) - Load when: producing the report or handing off.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Assessment rubric](references/assessment-rubric.md), [risk register template](references/risk-register-template.md) and [tech debt indicators](references/tech-debt-indicators.md) - Load when: scoring or recording a finding.

