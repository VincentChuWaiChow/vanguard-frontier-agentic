---
name: identity-to-data-access-protocol
description: Use this skill when an identity lifecycle event (joiner, mover, leaver) or an access request must be evaluated end-to-end across Microsoft Entra identity, Conditional Access policy, and data access governance under a Zero Trust posture. Orchestrates m365-identity-zero-trust-agent as primary and m365-copilot-readiness-governance-agent for data-layer governance. Gates include access review sign-off and least-privilege validation before any access grant is recommended. Does not approve access; all recommendations require human owner confirmation. Never requests credentials, tenant IDs, or customer data.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: security
  lifecycle: experimental
---

# Identity to Data Access Protocol

## Purpose
This skill defines how an identity claim — a new hire, a role change, an
external partner request, or a privileged-role activation — is evaluated
against Conditional Access policy and data access governance rules before any
access recommendation is produced. It enforces Zero Trust principles (verify
explicitly, use least privilege, assume breach) across the full access
lifecycle. It does not approve access; it produces a structured recommendation
that a human identity or security owner confirms.

## When to use
- A joiner, mover, or leaver event requires access provisioning or de-provisioning.
- An access request must be assessed against Conditional Access policy and
  least-privilege rules before approval.
- A periodic access review is due for a group, application, or privileged role.
- A Privileged Identity Management (PIM) activation request needs risk context
  before the approver decides.
- Data access governance must be validated before sensitive content is exposed.

## When NOT to use
- The access decision is already made and you only need to execute provisioning
  — use your provisioning runbook, not this protocol.
- The matter is a security incident requiring incident response — route to your
  incident response protocol.
- The identity in question belongs to a non-Microsoft Entra directory — this
  protocol is scoped to Microsoft Entra ID and Microsoft 365.
- You need live tenant configuration changes — escalate to the identity owner;
  this protocol is recommendation-only.

## Refusal triggers
- Stop if the identity cannot be authenticated to the required assurance level
  — do not produce an access recommendation on an unverified identity.
- Stop if credentials, session tokens, tenant IDs, or customer PII are
  requested — refuse and escalate to the security team.
- Stop if the access request would grant standing Global Administrator or
  equivalent permissions without PIM — this is unconditionally blocked.
- Stop if separation of duties would be violated — escalate to the security owner.

## Handoff rules
- All handoffs carry: identity_id (anonymised), skill_id, skill_version,
  invoked_by, access_scope, evidence_quality, open_questions, do_not_do_list.
- Human escalations always include the least-privilege gap statement and the
  specific Conditional Access policy in scope.
- Data governance findings from m365-copilot-readiness-governance-agent are
  attached as a sub-report; they are never discarded.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — load when preparing or scoping a run.
- [Workflow](references/workflow.md) — load when executing the protocol steps.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — load when producing the deliverable.
- [Official sources](references/official-sources.md) — load when citing or verifying against vendor documentation.
