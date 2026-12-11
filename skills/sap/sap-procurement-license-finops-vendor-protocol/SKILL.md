---
name: sap-procurement-license-finops-vendor-protocol
description: Cross-functional coordination protocol governing handoff contracts between SAP Procurement/License, FinOps, and Vendor Management. Activates on BTP consumption spikes, entitlement changes, license compliance events, RISE/SLA issues, vendor lock-in exposure, contractual risk, underused subscriptions, and over-provisioned services. Advisory and audit only — no live mutation.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: finops
  lifecycle: experimental
---

# SAP Procurement / License / FinOps / Vendor Protocol

## Purpose

This skill is a cross-functional coordination and handoff contract between four complementary advisory roles: SAP license and BTP consumption analysis, procurement and Ariba value-leakage review, RISE/SLA and vendor-risk assessment, and BTP entitlement governance oversight. It defines when each role activates, what evidence each role requires before it can produce output, how findings are handed off between roles, who holds decision rights over contractual and provisioning actions, and what approval is required before any irreversible change is recommended to a downstream guarded-mutating operator.

This protocol never mutates. It never invokes or bypasses any guarded-mutating operator gate. It produces advisory packages, handoff summaries, and escalation triggers only.

## When to use

Activate this protocol when one or more of the following conditions apply:

- BTP service consumption has spiked unexpectedly — credits consumed faster than forecast, or a subaccount is consuming entitlements beyond its approved budget.
- An entitlement change is planned or requested — new service enablement, quota increase, or entitlement transfer between subaccounts or directories.
- A license compliance review is required — SAP S/4HANA user counts, named user vs. concurrent user reclassification, indirect access exposure, or measurement audit preparation.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and require explicit human approval before any recommendation is executed:

- Full list of gated actions and their required approvals are in the approvals reference below; they must not proceed without them.
- All cross-function actions require written approval.
- All evidence must be redacted before processing — SAP contract IDs, agreement numbers and commercial unit prices; PII; OAuth tokens, service keys, API keys and platform credentials; customer names, tenant IDs and cost center codes beyond the minimum needed to identify the responsible business unit — with redacted fields labelled `[REDACTED]`. Full policy in the approvals reference.

This protocol does not invoke `sap-btp-entitlement-guarded-operator-agent` or any other operator gate. It produces a signed handoff package. A human must present that package to the operator gate and confirm approval before any mutation proceeds.

## Refusal conditions

This protocol refuses to proceed when:

- No consumption snapshot or entitlement inventory has been provided — advisory output without evidence is not reliable.
- A request is made to directly invoke `sap-btp-entitlement-guarded-operator-agent` or any other operator gate from within this protocol — that gate is human-mediated only.
- Raw contract pricing, commercial unit prices, or supplier margin data are submitted without redaction — request redaction before proceeding.
- A request is made to recommend an irreversible action without identifying the human approver — the approver must be named before the package is finalized.
- The trigger event is outside the scope defined in "When to use" — redirect to the appropriate protocol or skill.

## References

Load only when needed:

- [Approvals and gates](references/approvals-and-gates.md) — Load when: on receiving any evidence, before approving, routing or recommending any irreversible action, or sharing evidence across functions.
- [Participants and decision rights](references/participants-and-decision-rights.md) — Load when assigning an agent or owner or choosing an escalation path.
- [Evidence and audit](references/evidence-and-audit.md) — Load when assembling required evidence, the audit package, or labelling claims.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Every protocol session must return, at minimum:

- **Irreversible-action gate status** — whether irreversible actions are in scope and whether human approval has been confirmed.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
