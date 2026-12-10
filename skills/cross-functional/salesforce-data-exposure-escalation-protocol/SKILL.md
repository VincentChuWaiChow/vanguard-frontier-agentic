---
name: salesforce-data-exposure-escalation-protocol
description: 'Use this skill when a Salesforce data exposure event has been detected or is strongly suspected. Triggers include: guest-user data exposure via Experience Cloud, cross-org data sync without a Data Processing Agreement, regulated-data sync in Marketing Cloud without a consent map, Experience Cloud sharing-set widening affecting personal data, and Data Cloud cross-org sharing without appropriate controls. Trigger phrases: "guest user can see records they should not", "data syncing across orgs without DPA", "sharing set was widened in production", "marketing data sync without consent", "Data Cloud sharing concern". Do not use for routine permission reviews (use salesforce-permission-model-review-skill), for pre-change risk assessment (use salesforce-live-change-approval-protocol), or for general security questions not involving a suspected exposure event. This skill governs the immediate escalation response path: pause, preserve evidence, name controllers and processors, escalate to privacy counsel and security, and document.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: security
  lifecycle: experimental
---

# Salesforce Data Exposure Escalation Protocol

## Purpose
This skill defines the immediate escalation response path when a Salesforce
data exposure event has been detected or is strongly suspected. It exists
because exposure events in Salesforce orgs — particularly involving guest
users, Experience Cloud, Data Cloud, or Marketing Cloud — can involve
regulated personal data that triggers legal notification obligations. The
protocol must be followed immediately; it is not advisory after a trigger fires.

## When to use
- A Salesforce data exposure event is detected or strongly suspected; the full trigger list is in the reference below.

## When not to use
- Routine permission review with no suspected exposure — use `salesforce-permission-model-review-skill`.
- Pre-change risk assessment before a deployment — use `salesforce-live-change-approval-protocol`.
- General security audit without a specific exposure event — use `salesforce-org-assessment-skill`.
- The trigger is hypothetical or a design question, not an observed event.

## Response digest

- Output ESCALATE immediately; recommend pausing, preserving evidence, and escalating to named human recipients.
- No self-remediation without human authorization.

## Redaction and privilege digest
- Never request secrets, credentials, tokens, session IDs or customer PII; replace org and user IDs with placeholders.
- Escalation records may be privileged; do not circulate them beyond the named recipients or draft customer communications without counsel.
- Full wording: [Safety rules](references/safety-rules.md).

## Stop conditions
- Invoker provides real PII, credentials, or customer data in the description — stop and ask for sanitized version.
- Invoker requests self-remediation without human involvement — stop and refuse; escalation requires human authorization.
- Notification obligation is asserted or denied without counsel — stop and state that legal determination is required.

## Security notes
- This protocol never determines whether regulatory notification is required.
  That is a legal determination for qualified privacy counsel.
- Pausing is always safer than attempting a silent configuration fix.
- Evidence must be preserved; do not recommend deletion of logs or configuration
  snapshots even if they contain evidence of misconfiguration.
- Salesforce Trust contacts are referenced for platform-level issues only;
  verify current contact information at https://help.salesforce.com/s/trust before use.

## References

- [Triggers, required inputs and escalation response path](references/inputs-and-response-path.md) — Load when checking the full trigger list, starting an escalation, or following the response path steps.
- [Workflow, evidence, output and handoff](references/workflow-and-output.md) — Load when following the workflow, shaping the output, or handing off.
- [Redaction and privilege rules](references/safety-rules.md) — Load when always, before reviewing or sharing any exposure description or escalation record.
