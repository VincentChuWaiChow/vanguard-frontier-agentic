---
name: salesforce-permission-model-review-skill
description: 'Use this skill when Salesforce profiles, permission sets, permission set groups, permission set licenses, muting permission sets, sharing rules, OWD, role hierarchy, IP restrictions, or session policies must be reviewed for toxic combinations and over-privilege. Flags: ModifyAllData with broad assignment, ViewAllData on PII objects, API Enabled without IP restriction, Customize Application outside admin profiles, and sharing-rule widening on regulated-data objects. Trigger phrases: "review this permission model", "check for toxic permission combinations", "is this permission set safe", "review sharing rules on this object", "assess our OWD and role hierarchy". Do not use when you need a full org posture review (use salesforce-org-assessment-skill), when metadata quality is the focus (use salesforce-metadata-review-skill), or when a live permission change is being proposed (use salesforce-live-change-approval-protocol). Works from sanitized exports only; never requests live org access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: security
  lifecycle: experimental
---

# Salesforce Permission Model Review Skill

## Purpose
This skill reviews the Salesforce permission model — profiles, permission sets,
permission set groups, permission set licenses, muting permission sets, sharing
rules, OWD, role hierarchy, IP restrictions, and session policies — for
over-privilege, toxic combinations, and sharing design risk. It flags
combinations that create security or compliance exposure and produces a
structured findings report. It does not access live orgs or authorize changes.

## When to use
- A permission audit is required before a compliance review or certification.
- A new permission set or profile is being designed and needs adversarial review.
- Guest-user access patterns or sharing rule changes need security review.
- A toxic-permission alert has been raised and must be investigated.

## When not to use
- Full org posture assessment — use `salesforce-org-assessment-skill`.
- Metadata quality review (fields, layouts) — use `salesforce-metadata-review-skill`.
- Live permission change proposal — use `salesforce-live-change-approval-protocol`.
- Data exposure event response — use `salesforce-data-exposure-escalation-protocol`.

## Workflow

1. Confirm the minimum payload: sanitized permission exports and context.
2. Review profiles, permission sets, permission set groups and muting, the sharing model, guest users, IP and session policies.
3. Match findings against the toxic combination registry.
4. Emit the findings report; hand off per the handoff rules.

## Safety and Security Boundaries

- Read-only static review; never request live org access or run SOQL queries.
- Sanitized inputs only; refuse any input containing credentials or session tokens.
- Never request secrets, OAuth tokens, session IDs, MFA seeds or customer PII; use placeholders for IDs and no user names.
- Guest-user PII exposure is always escalation-grade: stop, output ESCALATE, invoke salesforce-data-exposure-escalation-protocol.
- Critical toxic combination in production: stop and require human review.
- Remediation requires human-authorized change management.

## References

- [Minimum payload and workflow](references/workflow.md) - Load when: running a review.
- [Toxic combination registry](references/toxic-combination-registry.md) - Load when: rating a finding.
- [Output format and handoff](references/response-contract.md) - Load when: producing the report or handing off.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [FLS patterns](references/fls-review-patterns.md), [permission set strategy](references/permission-set-strategy.md) and [toxic combinations](references/toxic-combinations.md) - Load when: judging a specific finding.

