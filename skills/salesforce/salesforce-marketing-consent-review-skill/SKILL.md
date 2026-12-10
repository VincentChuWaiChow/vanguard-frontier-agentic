---
name: salesforce-marketing-consent-review-skill
description: 'Use this skill when marketing data flows must be reviewed for consent capture, lawful basis, purpose limitation, preference center coverage, suppression list integrity, subscriber-key collision risk, deliverability authentication (SPF, DKIM, DMARC), and unsubscribe link integrity. Covers Marketing Cloud, Account Engagement (formerly Pardot), Data Cloud, and related marketing orchestration tools. Trigger phrases: "review our marketing consent model", "check this Marketing Cloud data flow for consent", "is our preference center compliant", "review subscriber key design", "check SPF and DKIM for our sending domain". Do not use when the subject is a general Salesforce integration not involving marketing data (use salesforce-integration-review-skill), when a live Marketing Cloud change is being deployed (use salesforce-live-change-approval-protocol), or when a data exposure event has occurred (use salesforce-data-exposure-escalation-protocol). Works from sanitized design documents and configuration exports only; never requests live credentials or accesses marketing accounts.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: compliance
  lifecycle: experimental
---

# Salesforce Marketing Consent Review Skill

## Purpose
This skill reviews marketing data flows for consent capture, lawful basis,
purpose limitation, preference center coverage, suppression list integrity,
subscriber-key collision risk, deliverability authentication, and unsubscribe
link integrity. It exists because marketing data flows — particularly in
Marketing Cloud , Account Engagement
, and Data Cloud
 — frequently cross jurisdictions and
involve regulated personal data subject to GDPR, CCPA, CASL, and other
consent-based frameworks. It does not access live marketing accounts or
authorize changes.

## When to use
- A marketing data flow is being designed or reviewed for compliance.
- A consent model is being assessed for a new campaign or channel.
- A deliverability issue may be related to authentication configuration.
- A preference center redesign needs consent-model review.
- A subscriber-key migration or Data Cloud integration is planned.

## When not to use
- General Salesforce integration (no marketing data) — use `salesforce-integration-review-skill`.
- Live Marketing Cloud change deployment — use `salesforce-live-change-approval-protocol`.
- Data exposure event response — use `salesforce-data-exposure-escalation-protocol`.
- Full org assessment — use `salesforce-org-assessment-skill`.

## Inputs and evidence
- Required inputs and evidence rules are in [Inputs and Evidence](references/inputs-and-evidence.md).
## Workflow
- Follow the ordered review steps in [Workflow](references/workflow.md); each step flags findings and feeds the risk register.
## Response
- Use the output structure, handoff fields and audit log fields in [Response Contract](references/response-contract.md).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs (replace with placeholders) before sharing in outputs.
- Subscriber data, email addresses, and contact records must not appear in outputs.

## Stop conditions
- Data flow involves regulated health or financial data sent for marketing purposes
  without documented consent — fire production-data-exposure gate and escalate.
- Suppression list is confirmed as stale and sends are ongoing — Critical finding;
  recommend immediate send pause for human review.
- Lawful basis is absent for GDPR-jurisdiction subscribers — Critical finding;
  escalate to privacy counsel before any further sends.

## Safety digest
- Read-only static review; never accesses live Marketing Cloud accounts or APIs.
- Lawful basis findings are not legal conclusions; route to qualified privacy counsel and regulated-data flows to compliance review.
- Treat unsubscribe failures as High; verify SPF, DKIM and DMARC findings against current DNS records.
- Full wording: [Safety Rules](references/safety-rules.md) — Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## References
- [Workflow](references/workflow.md) — Load when: performing the review steps in detail.
- [Inputs and Evidence](references/inputs-and-evidence.md) — Load when: checking required inputs or the evidence behind a finding.
- [Response Contract](references/response-contract.md) — Load when: composing the output, handing off, or recording the audit log.
