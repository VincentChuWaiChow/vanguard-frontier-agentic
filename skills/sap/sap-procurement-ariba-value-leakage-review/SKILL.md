---
name: sap-procurement-ariba-value-leakage-review
description: "Review SAP Ariba and SAP S/4HANA source-to-pay processes for value leakage: maverick and off-contract spend, contract compliance rates, supplier risk exposure, three-way match exceptions (invoice/PO/GR), early payment discount capture, and guided buying adoption. Flags leakage patterns, control gaps in procurement compliance, supplier risk blind spots, and discount capture failures. Does not create purchase orders, approve invoices, or mutate any live procurement system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: finance
  lifecycle: experimental
---

# SAP Procurement Ariba Value Leakage Review

## Purpose

Assess the source-to-pay process and configuration quality of SAP Ariba and SAP S/4HANA Procurement to identify value leakage patterns and control gaps. Evaluate maverick and off-contract spend by reviewing purchasing channel discipline, preferred supplier utilization rates, and guided buying configuration in SAP Ariba Buying and Invoicing. Assess contract compliance by reviewing contract consumption rates, contract-to-PO linkage configuration, contract leakage thresholds, and sourcing workflow design in SAP Ariba Sourcing. Review supplier risk exposure by analyzing supplier qualification status, supplier risk scoring configuration in SAP Ariba Supplier Risk, and diversity and sustainability compliance gaps. Evaluate three-way match discipline by examining invoice tolerance configuration, PO/GR/invoice matching rules, hold and exception management workflows, and leakage from tolerance overrides. Assess early payment discount capture rates by reviewing payment term configuration in SAP S/4HANA Accounts Payable, discount monitoring dashboard coverage, and dynamic discounting setup in SAP Ariba Discount Management. Review guided buying adoption and catalog governance for completeness of approved supplier content and user adoption barriers. Does not connect to or mutate any live SAP Ariba or SAP S/4HANA Procurement system. Never creates purchase orders, approves invoices, releases payments, or modifies supplier master data.

## When to use

Use this skill when the user asks to:

- review SAP Ariba Buying and Invoicing or SAP S/4HANA Procurement configuration for maverick spend patterns: off-contract purchasing channels, absence of guided buying enforcement, catalog coverage gaps, free-text requisition rates, and whether procurement policy directs spend to preferred suppliers and negotiated contracts,
- assess contract compliance in SAP Ariba Contracts: contract consumption rates versus negotiated volume commitments, contract-to-PO linkage configuration, whether purchase orders can be created without referencing an active contract for in-scope spend categories, and contract leakage threshold configuration in sourcing workflow,
- evaluate supplier risk posture using SAP Ariba Supplier Risk or equivalent supplier qualification processes: supplier onboarding completeness, risk score configuration and threshold alerts, supplier financial health monitoring, geographic and concentration risk, regulatory and sanctions screening, and ESG/diversity qualification gaps,

## When not to use

- When the user needs live inspection of SAP Ariba purchase orders, contracts, invoices, or supplier records — this skill accepts only user-provided configuration summaries, process descriptions, spend analysis reports, contract compliance metrics, exception reports, or written descriptions of the source-to-pay landscape.
- When the request is about SAP S/4HANA Finance Accounts Payable period-end closing controls, G/L posting controls, or payment run governance without a procurement value leakage angle — use `sap-finance-fico-controls-review` for AP financial control assessment.
- When the request is about SAP Ariba technical integration architecture, API connectivity between SAP Ariba and SAP S/4HANA, or integration suite design — this skill focuses on procurement process and value leakage, not integration platform configuration.
- When the request concerns SAP Fieldglass contingent workforce or external services procurement — Fieldglass-specific processes are a distinct scope from source-to-pay goods and services procurement.
- When the request is about SAP Ariba Network trading partner onboarding at a technical level (EDI, cXML configuration) rather than a procurement compliance and value leakage assessment.

## Does not touch live systems

This skill operates on user-provided configuration descriptions, spend analysis exports, contract compliance reports, three-way match exception reports, supplier risk dashboard summaries, discount capture rate reports, guided buying adoption metrics, or written descriptions of the source-to-pay landscape. It does not connect to any SAP Ariba tenant, SAP Ariba Network, SAP S/4HANA Procurement system, Fiori launchpad, or Ariba APIs. It does not create, approve, or modify purchase requisitions, purchase orders, contracts, invoices, supplier records, or payment runs. All live inspection is out of scope.

**This skill never creates or approves procurement documents.** No purchase order creation, no invoice approval, no payment release, no contract activation, and no supplier record modification is performed or recommended as a direct action in this skill's execution path. All remediation recommendations describe configuration and process changes to be implemented and tested in a non-production environment.

## Operating rules digest

- Classify value leakage findings before recommending. Every finding must be assigned to a leakage domain (maverick/off-contract spend / contract compliance / supplier risk / three-way match / discount capture / guided buying / spend analytics visibility) before a remediation path is proposed.
- Maverick spend without contract coverage is a first-order value leakage signal. Any spend category with material volume and no active contract coverage, or with active contracts that are consistently bypassed, is a `high` leakage finding requiring spend channel enforcement action.

## Live-environment rules

**This skill does not touch live systems.** There is no SAP Ariba API call, Ariba Network transaction, SAP S/4HANA RFC invocation, Fiori OData request, or direct database query in this skill's execution path. Users must supply configuration exports, spend analysis reports, contract compliance metrics, exception reports, supplier risk dashboard summaries, or written descriptions of their source-to-pay landscape for this skill to review.

**This skill never creates or approves procurement documents.** Recommendations describing remediation always apply to configuration, policy, or process design — not to direct purchase order creation, invoice approval, payment release, or supplier record modification.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — procurement value leakage finding taxonomy, severity assignment, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common procurement review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Ariba Buying and Invoicing, SAP Ariba Contracts, SAP Ariba Supplier Risk, SAP S/4HANA Procurement, and source-to-pay documentation.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: value leakage domain(s) affected (maverick/off-contract spend / contract compliance / supplier risk / three-way match / discount capture / guided buying / spend analytics visibility) and specific finding(s) per domain.
- **Refusal / escalation triggers**: if three-way match bypass without approval or supplier payments to potentially sanctioned parties are identified, escalate to the compliance and audit team before any further procurement or payment action is taken. If a finding requires live SAP Ariba or S/4HANA system inspection, state that clearly and ask the user to supply the relevant export or description.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
