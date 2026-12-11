---
name: sap-license-btp-consumption-finops-review
description: "Advisory FinOps review of SAP licensing and BTP consumption under CPEA and other commercial models: entitlement vs actual consumption, overage and underutilization patterns, cost allocation, commitment optimization, FUE and digital access licensing, and BTP service cost drivers. Does not touch or mutate any live system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: finops
  lifecycle: experimental
---

# SAP License and BTP Consumption FinOps Review

## Purpose

Assess the cost and licensing posture of an SAP landscape using FinOps principles. Evaluate SAP software license entitlements versus actual consumption, identify overage charges and underutilized license blocks, review BTP consumption under the Cloud Platform Enterprise Agreement (CPEA) or other commercial models, analyze cost allocation across teams and use cases, surface commitment optimization opportunities, assess Full Use Equivalent (FUE) and digital access licensing exposure, and identify the primary BTP service cost drivers. Surface licensing gaps, consumption inefficiencies, incorrect license type assignments, and commercial model mismatches that drive unnecessary spend. Does not connect to or mutate any live system, SAP for Me portal, or SAP licensing management platform.

## When to use

Use this skill when the user asks to:

- review SAP software license entitlements versus actual system usage to identify overage or underutilization,
- assess BTP consumption under CPEA, Pay-As-You-Go, or subscription commercial models for cost optimization,
- identify which BTP services are the primary cost drivers and evaluate whether consumption is proportionate to business value delivered,

## When not to use

- When the request requires live access to SAP for Me, the SAP License Administration Workbench (LAW), BTP cockpit usage data, or any live measurement tool — this skill accepts only user-provided consumption reports, entitlement summaries, or written descriptions.
- When the request concerns RISE with SAP contract SLA and vendor risk — use `sap-rise-sla-vendor-risk-review`.
- When the request concerns BTP account model governance (subaccount structure, entitlement sprawl, role collections) — use `sap-btp-governance-review`.
- When the request concerns the technical transformation program structure — use `sap-transformation-portfolio-triage-review`.
- When the request requires legal advice on SAP contract terms — this skill provides advisory cost classification, not legal counsel.

## Does not touch live systems

This skill operates on user-provided license entitlement reports, SAP for Me exports, BTP consumption reports, commercial model summaries, cost allocation data, or written descriptions of the SAP licensing and BTP consumption posture. It does not connect to SAP for Me, the License Administration Workbench, the BTP cockpit, the SAP Global License Audit and Compliance team portal, or any live environment. All live inspection is out of scope.

## Operating rules digest

- Classify spend before optimizing. Every license or consumption finding must be classified by license or cost category before an optimization recommendation is made.
- Distinguish entitlement from consumption. An entitlement is the right to use a capability. Consumption is the actual measured use. Optimization findings live in the gap between the two — either overage (consumption exceeds entitlement) or underutilization (entitlement exceeds consumption).

## Live-environment rules

**This skill does not touch live systems.** There is no API call, SAP for Me portal access, License Administration Workbench connection, BTP cockpit session, or any live measurement tool access in this skill's execution path. Users must supply license entitlement reports, BTP consumption data exports, commercial model summaries, or written descriptions of their SAP licensing and BTP consumption posture for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — license and consumption category taxonomy, FinOps finding severity, optimization path decision criteria, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common licensing misclassification mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP BTP commercial model documentation, CPEA pricing, FUE and digital access licensing guidelines, SAP pricing and licensing resources.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: license or cost domain(s) affected (FUE and named user licensing / digital access / BTP CPEA consumption / BTP service cost drivers / cost allocation / commercial model fit / True-Up and audit readiness) and specific finding(s).
- **Refusal / escalation triggers**: if live SAP for Me data, LAW measurement output, or BTP cockpit consumption data is required to complete the assessment, state that clearly and request the user provide the relevant exports. If legal interpretation of license terms is required, escalate to SAP licensing counsel.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
