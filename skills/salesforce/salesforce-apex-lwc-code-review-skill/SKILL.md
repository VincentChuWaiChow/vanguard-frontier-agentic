---
name: salesforce-apex-lwc-code-review-skill
description: 'Use this skill when Salesforce Apex classes, triggers, Lightning Web Components (LWC), or async jobs (Queueable, Batch, Future, Schedulable) must be reviewed for security vulnerabilities and governor-limit risk. Flags: SOQL and DML inside loops, missing test coverage patterns, WITH SECURITY_ENFORCED or WITH USER_MODE or stripInaccessible usage, sharing keyword omission, governor-limit risk, LWC XSS surface, and Locker Service issues. Trigger phrases: "review this Apex class", "check this trigger for SOQL in loops", "is this LWC safe", "review this batch job", "check sharing enforcement in this code". Do not use when Flow automation (not code) is the primary subject (use salesforce-flow-automation-review-skill), when metadata quality is the focus (use salesforce-metadata-review-skill), or when a live code deployment is proposed (use salesforce-live-change-approval-protocol). Works from pasted code only; never requests live org access or executes code.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: security
  lifecycle: experimental
---

# Salesforce Apex and LWC Code Review Skill

## Purpose
This skill reviews Salesforce Apex classes, triggers, Lightning Web Components
(
LWC), and async jobs for security
vulnerabilities, governor-limit risk, test coverage patterns, and sharing
enforcement. It flags patterns that cause data exposure, runaway resource
consumption, or privilege escalation. It does not execute code, access live
orgs, or authorize deployments.

## When to use
- Apex or LWC code must be reviewed before a release.
- A code review has raised security or governor-limit concerns.
- A trigger is suspected of causing SOQL or DML governor limit errors.
- LWC components are being reviewed for XSS or Locker Service issues.
- Async job design (Batch, Queueable, Future, Schedulable) needs safety review.

## When not to use
- Flow automation (not code) is the primary subject — use `salesforce-flow-automation-review-skill`.
- Metadata quality (not code logic) — use `salesforce-metadata-review-skill`.
- Live code deployment proposal — use `salesforce-live-change-approval-protocol`.
- Full org posture assessment — use `salesforce-org-assessment-skill`.

## Workflow

Review in order, flagging each pattern with a severity and recommendation:
1. SOQL and DML inside loops; 2. sharing enforcement; 3. field-level security.
4. Governor limit risk; 5. test coverage patterns.
6. LWC security surface; 7. async job design.

## Safety
- Static, read-only review: never request secrets, credentials, tokens, session IDs or customer PII.
- Replace org and user IDs with placeholders; stop if pasted code holds live credentials or PII.
- `without sharing` on PII-handling classes must be flagged for compliance review.
- Test code with real org IDs or customer emails must be refused.

## Stop conditions
- Pasted code contains live credentials, session tokens, or customer PII in comments — stop and ask for sanitized version.
- Critical `without sharing` on PII-handling class in production — flag immediately and require human review.
- SOQL-in-loop count is very high (systemic) — escalate to salesforce-org-assessment-skill for full automation review.

## Security notes
- Read-only static code review; never executes code or requests live org access.
- `without sharing` is a security-relevant decision; every usage must have documented justification.
- LWC XSS patterns are particularly high risk in Experience Cloud guest-user context.
- Test class quality is a proxy for deployment safety; missing assertions are a reliability risk.

## References
- [Inputs and evidence](references/inputs-and-evidence.md) - Load when: preparing the payload or judging evidence.
- [Review workflow](references/review-workflow.md) - Load when: performing the review.
- [Output format](references/output-format.md) - Load when: emitting findings.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Handoff and audit fields](references/handoff-and-audit.md) - Load when: handing off or writing the audit entry.
