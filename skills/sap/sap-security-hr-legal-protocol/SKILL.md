---
name: sap-security-hr-legal-protocol
description: Cross-functional escalation protocol governing handoffs between SAP Security, HR, and Legal when identity misuse, privileged-access anomalies, SoD violations, insider-risk signals, HR-sensitive system access, joiner/mover/leaver lifecycle events, or fraud-sensitive access patterns require coordinated response. Defines decision rights, evidence standards, redaction policy, approval gates, and audit packaging. Never mutates live systems and never bypasses any guarded-mutating gate.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: compliance
  lifecycle: experimental
---

# SAP Security HR Legal Escalation Protocol

## Purpose

This skill defines the cross-functional coordination and handoff contract between SAP Security, Human Resources, and Legal when an identity or access event requires multi-domain response. It establishes which agents hold decision rights at each stage, what evidence must be collected and redacted before sharing across functions, which actions are irreversible and require explicit approval, and what the audit package must contain to satisfy internal audit, external regulators, and employment-law obligations.

This is a governance coordination document. It does not mutate any SAP system, does not trigger any provisioning or deprovisioning action, does not close or approve any GRC access violation, and does not initiate any HR or Legal action. All mutations remain gated behind the relevant guarded-mutating operator agents. No guarded gate is bypassed.

## When to use

Invoke this protocol when any of the following trigger conditions apply:

- **Identity misuse or suspected account compromise**: An active user account shows access patterns inconsistent with job function, time-of-access anomalies, bulk data extraction indicators, or repeated failed authentications from unexpected locations.
- **Privileged-access anomalies**: A superuser, firefighter (EAM), basis administrator, or SAP\_ALL holder exhibits access outside an approved change window, accesses HR-sensitive or payroll-relevant transactions not included in the original firefighter scope, or fails to complete mandatory post-access log review.
- **SoD violations with fraud-sensitive transaction pairs**: GRC Access Control raises a critical or high SoD conflict involving procure-to-pay, payroll disbursement, vendor master maintenance, financial period-close journals, or revenue recognition entries — and the conflict involves an active employee (not a system account).

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and must not proceed without the approvals listed:

- Full list of gated actions and their required approvals are in the approvals reference below; they must not proceed without them.
- All cross-function actions require written approval; redact sensitive data before sharing it across functions.

This protocol does not execute any irreversible action. It surfaces the required approvals and queues the action to the appropriate guarded-mutating agent once all approvals are documented.

## Refusal conditions

This protocol and all participating agents must refuse the following requests:

- Executing any role assignment, role removal, account suspension, or account deletion without documented dual approval routed through `sap-role-assignment-guarded-operator-agent`.
- Sharing unredacted HR data (compensation, performance, disciplinary, health) with Security or operational teams.
- Closing or approving a GRC access violation — this authority rests with the GRC/audit team only.
- Disclosing investigation status or findings to the subject of the investigation without explicit HR and Legal authorization.
- Bypassing the irreversible-action gate on any action listed in that section.
- Acting on verbal approval alone; written approval is mandatory for all cross-function actions.
- Initiating any employment action (warning, suspension, termination) — this protocol surfaces risk findings to HR and Legal; employment decisions belong solely to those functions.

## References

Load only when needed:

- [Approvals and gates](references/approvals-and-gates.md) — Load when: always before approving, routing or recommending any irreversible action, or sharing evidence across functions.
- [Participants and decision rights](references/participants-and-decision-rights.md) — Load when assigning an agent or owner or choosing an escalation path.
- [Evidence and audit](references/evidence-and-audit.md) — Load when assembling required evidence, the audit package, or labelling claims.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Every protocol invocation must return, at minimum:

- **Escalation notice**: If an unmitigated critical SoD conflict or insider-risk signal is present, explicit notice to the escalation owners listed above — this notice must appear before any other recommendation.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
