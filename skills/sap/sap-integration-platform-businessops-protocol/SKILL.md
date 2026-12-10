---
name: sap-integration-platform-businessops-protocol
description: Cross-functional coordination protocol governing handoff contracts between SAP Integration, Platform Engineering, and Business Operations. Activates on failed integration flows, API throttling, event delivery failures, broken partner integrations, data replication failures, middleware instability, and business-process outage. Advisory and audit only — no live mutation.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: operational
  lifecycle: experimental
---

# SAP Integration / Platform / Business Operations Protocol

## Purpose

This skill is a cross-functional coordination and handoff contract between four complementary advisory roles: SAP Integration Suite flow review, Cloud ALM SRE incident analysis, integration flow governance oversight, and BTP account entitlement governance review. It defines when each role activates, what evidence each role requires before it can produce output, how findings are handed off between roles, who holds decision rights over integration and platform remediation actions, and what approval is required before any irreversible change is recommended to a downstream guarded-mutating operator.

This protocol never mutates. It never invokes or bypasses any guarded-mutating operator gate. It produces advisory packages, incident handoff summaries, and escalation triggers only.

## When to use

Activate this protocol when one or more of the following conditions apply:

- An integration flow has failed, is in an error state, or is producing incorrect output — including iFlow failures in SAP Integration Suite, failed message mappings, or broken adapter configurations.
- API throttling or rate-limit responses are being returned by SAP Integration Suite, SAP API Business Hub, or a connected system — impacting business processes that depend on real-time data exchange.
- Event delivery has failed — including SAP Event Mesh messages that are stuck, undelivered, or accumulating in dead-letter queues.

## Redaction policy (digest)

All evidence submitted to this protocol must be redacted before processing:

- Remove all OAuth tokens, Basic Authentication credentials, client secrets, API keys, and certificate private keys from adapter configurations and trace logs.

This protocol does not store, persist, or transmit evidence artifacts. Evidence is used only within the advisory session in which it is provided.

## Irreversible-action gate (digest)

The following actions are classified as irreversible or high-consequence and require explicit human approval before any recommendation is executed:

This protocol does not invoke `sap-integration-flow-guarded-operator-agent` or any other operator gate. It produces a signed handoff package. A human must present that package to the operator gate and confirm approval before any mutation proceeds.

## Refusal conditions

This protocol refuses to proceed when:

- No incident description, error message, or monitoring artifact has been provided — advisory output without evidence is not reliable.
- A request is made to directly invoke `sap-integration-flow-guarded-operator-agent` from within this protocol — that gate is human-mediated only.
- Raw credentials, OAuth tokens, API keys, or certificate private keys are present in submitted artifacts without redaction — request redaction before proceeding.
- A request is made to recommend an irreversible action without identifying the human approver — the approver must be named before the package is finalized.
- The trigger event is outside the scope defined in "When to use" — redirect to the appropriate protocol or skill.
- A request is made to access live SAP Integration Suite APIs, execute adapter operations, or inspect live message processing logs directly — this protocol accepts only user-provided artifacts.

## References

Load only when needed:

- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Safety rules](references/safety-rules.md) — Load when always, before any workflow step runs (live call, retrieval, mutation or review) (full redaction policy and irreversible-action list).
- [Participating agents](references/protocol-roles.md) — Load when deciding which advisory roles to activate.
- [Required evidence](references/required-evidence.md) — Load when checking that the activating party has supplied enough evidence.
- [Decision rights, escalation owners and approval requirements](references/decision-rights.md) — Load when naming approvers, escalation owners or approval forms.
- [Audit package](references/audit-package.md) — Load when closing a session or assembling the handoff package.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response.
