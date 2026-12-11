---
name: sap-release-cutover-finance-controls-protocol
description: Cross-functional coordination protocol governing handoffs between SAP Release Management, Business Process Owners, and Finance Controls for transport imports, production freeze enforcement, cutover readiness, financial-period close, O2C/P2P business process continuity, inventory valuation, revenue recognition impact, and hypercare. Defines go/no-go decision rights, irreversible-action gates, rollback requirements, and audit packaging. Never mutates live systems and never bypasses any guarded-mutating gate.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: compliance
  lifecycle: experimental
---

# SAP Release Cutover Finance Controls Protocol

## Purpose

This skill defines the cross-functional coordination and handoff contract between SAP Release Management, Business Process Owners, and Finance Controls when a transport import, production system cutover, or release-window event intersects with financial-period integrity, business process continuity, or hypercare obligations. It establishes go/no-go decision rights, evidence requirements for release readiness, rollback plan requirements, financial controls impact assessment gates, and the audit package structure required for SOX and internal audit compliance.

This is a governance coordination document. It does not import transports, execute cutover scripts, modify financial posting periods, close sales documents, or trigger any system action. All mutations remain gated behind the relevant guarded-mutating operator agents. No guarded gate is bypassed.

## When to use

Invoke this protocol when any of the following trigger conditions apply:

- **Transport import to production**: One or more transports are queued for import into an SAP production system (ECC, S/4HANA on-premise or Private Cloud Edition, SAP BTP ABAP environment) and the import window intersects with a financial-period boundary, a business-critical operational window (payroll run, customer invoice processing, period-end closing cockpit activity), or a known high-risk change category.
- **Production freeze enforcement**: A production freeze period has been declared (period-end close, quarter-end, year-end, regulatory reporting deadline, merger/acquisition close date, major SAP upgrade) and a change request has been submitted requesting an exception to the freeze.
- **Cutover readiness**: An SAP implementation or upgrade project is approaching the go-live cutover date and the cutover readiness checklist (technical, functional, data migration, and finance controls) has not been fully signed off.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and must not proceed without the approvals listed:

- Full list of gated actions and their required approvals are in the approvals reference below; they must not proceed without them.
- All cross-function actions require written approval; redact sensitive data before sharing it across functions.

This protocol does not execute any of these actions. It surfaces the required approvals and routes the action to `sap-guarded-transport-import-operator-agent` once all approvals are documented.

## Refusal conditions

This protocol and all participating agents must refuse the following requests:

- Queuing a transport for import to production via `sap-guarded-transport-import-operator-agent` without all required written approvals.
- Approving or recommending approval of a freeze exception without Finance Controls written assessment.
- Declaring cutover go/no-go without a fully assessed readiness checklist and documented sign-offs from all required functions.
- Recommending rollback of financial configuration without Finance Controls confirmation that the rollback restores rather than further disrupts financial integrity.
- Accepting verbal approval for any cross-function release, cutover, or financial controls action.
- Bypassing any irreversible-action gate listed in this protocol.
- Importing or recommending import of transports that modify closed-period financial configuration without CFO and Finance Controls written approval.
- Closing a hypercare incident as resolved without Business Process Owner confirmation and KPI baseline validation.

## References

Load only when needed:

- [Approvals and gates](references/approvals-and-gates.md) — Load when: always before approving, routing or recommending any irreversible action, or sharing evidence across functions.
- [Participants and decision rights](references/participants-and-decision-rights.md) — Load when assigning an agent or owner or choosing an escalation path.
- [Evidence and audit](references/evidence-and-audit.md) — Load when assembling required evidence, the audit package, or labelling claims.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Every protocol invocation must return, at minimum:

- **Escalation notice**: If a financial configuration import is pending during a freeze without required approvals, if a revenue recognition or inventory valuation impact is identified, or if a SOX IT general control failure is detected — the escalation notice must appear before any other recommendation, naming the escalation owners.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
