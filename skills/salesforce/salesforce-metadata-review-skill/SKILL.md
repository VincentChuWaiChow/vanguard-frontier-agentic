---
name: salesforce-metadata-review-skill
description: 'Use this skill when pasted or exported Salesforce metadata must be reviewed for over-customization, unused fields, hardcoded IDs, and deprecated metadata types. Covers: objects, fields, layouts, page layouts, Lightning record pages, profiles, permission sets, and sharing rules. Trigger phrases: "review this Salesforce metadata", "check this object definition", "are there deprecated metadata types here", "find hardcoded IDs in this profile", "review this permission set export". Do not use when you need a full org posture assessment (use salesforce-org-assessment-skill), when you need a permission model deep-dive across topology (use salesforce-permission-model-review-skill), or when you need to review automation logic (use salesforce-flow-automation-review-skill). Works from pasted or exported metadata only; never requests live org access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: platform
  lifecycle: experimental
---

# Salesforce Metadata Review Skill

## Purpose
This skill reviews pasted or exported Salesforce metadata for quality,
maintainability, security, and compliance indicators. It flags
over-customization, unused fields, hardcoded IDs, and deprecated metadata
types, and produces a structured findings report. It does not access live
orgs and does not authorize changes.

## When to use
- A metadata export (objects, fields, layouts, profiles, permission sets,
  sharing rules) needs review before a release.
- A code review has surfaced questions about the metadata surface.
- A technical debt assessment requires metadata-level findings.
- An audit requires documentation of deprecated or risky metadata patterns.

## When not to use
- Full org posture assessment — use `salesforce-org-assessment-skill`.
- Permission topology review across profiles and permission set groups — use `salesforce-permission-model-review-skill`.
- Automation logic review (Flow XML, validation rules) — use `salesforce-flow-automation-review-skill`.
- Live production change review — use `salesforce-live-change-approval-protocol`.

## Workflow

1. Confirm the minimum payload: sanitized metadata exports, metadata types, release context.
2. Review objects and fields, layouts, profiles and permission sets, sharing rules.
3. Flag deprecated metadata types and hardcoded IDs.
4. Emit the findings report; hand off per the handoff rules.

## Safety and Security Boundaries

- Read-only static review of exported metadata; never request live org access.
- Never request secrets, credentials, OAuth tokens, session IDs, MFA seeds or customer PII.
- Schema-level only: decline record-level data and ask for a schema-only export.
- Never repeat hardcoded ID values or real org and user IDs in output; describe pattern and location.
- Stop on live credentials, record-level PII or session tokens; escalate regulated-vertical orgs with unknown compliance scope.
- Deprecated-metadata flags are informational; migration requires human-authorized release planning.

## References

- [Minimum payload and workflow](references/workflow.md) - Load when: running a review.
- [Output format and handoff](references/response-contract.md) - Load when: producing the report or handing off.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Deprecated metadata](references/deprecated-metadata.md), [field hygiene](references/field-hygiene-rules.md) and [object design patterns](references/object-design-patterns.md) - Load when: judging a specific finding.

