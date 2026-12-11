---
name: sap-transformation-portfolio-triage-review
description: "Advisory triage of an SAP transformation program portfolio: workstream prioritization, dependency and risk mapping, value vs effort classification, readiness gating across S/4HANA, BTP, integration, and security workstreams, and RAID log assessment. Does not touch or mutate any live system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: architecture
  lifecycle: experimental
---

# SAP Transformation Portfolio Triage Review

## Purpose

Assess the portfolio-level posture of an SAP transformation program. Evaluate workstream prioritization, cross-workstream dependency mapping, risk and risk interdependency exposure, value vs effort classification, readiness gating criteria across S/4HANA conversion or greenfield, BTP platform adoption, integration modernization, and security workstreams, and the completeness of the RAID log (Risks, Assumptions, Issues, Decisions). Surface workstreams that are underplanned, sequenced incorrectly, missing readiness gates, or carrying unresolved cross-workstream dependencies that threaten the program. Does not connect to or mutate any live system, project tool, or SAP environment.

## When to use

Use this skill when the user asks to:

- triage an SAP transformation program portfolio to identify which workstreams are highest risk or blocking others,
- review workstream sequencing and dependency ordering across S/4HANA, BTP, integration, and security tracks,
- classify workstreams by value vs effort to support reprioritization or executive escalation,

## When not to use

- When the request requires live access to a project management tool, SAP Solution Manager, SAP Cloud ALM, or Jira — this skill accepts only user-provided descriptions, exports, or architecture documents.
- When the request concerns technical clean core compliance of specific ABAP objects — use `sap-clean-core-debt-review`.
- When the request is specifically about BTP account model governance — use `sap-btp-governance-review`.
- When the request concerns RISE with SAP contract obligations, SLA commitments, or vendor risk — use `sap-rise-sla-vendor-risk-review`.
- When the request is about SAP licensing cost optimization — use `sap-license-btp-consumption-finops-review`.

## Does not touch live systems

This skill operates on user-provided transformation program artifacts: project plans, workstream charters, RAID logs, dependency maps, architecture decision records, steering committee decks, or written descriptions of the program structure. It does not connect to SAP Cloud ALM, SAP Solution Manager, any SAP backend system, any cloud project management platform, or any live environment. All live inspection is out of scope.

## Operating rules digest

- Classify workstreams before prioritizing. Every workstream must be classified by type (S/4HANA conversion, BTP platform, integration modernization, data migration, security and compliance, change management, infrastructure) before sequencing recommendations are made.
- Use SAP Activate as the reference methodology. Workstream readiness gates correspond to SAP Activate phase exits (Prepare exit, Explore exit, Realize exit). Workstreams that enter a phase without completing the prior phase exit checklist carry structural program risk.

## Live-environment rules

**This skill does not touch live systems.** There is no API call, project tool connection, SAP system access, SAP Cloud ALM query, or Jira integration in this skill's execution path. Users must supply program artifacts, workstream descriptions, RAID log exports, or written descriptions of the transformation program structure for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — workstream classification taxonomy, risk severity, RAID assessment criteria, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common sequencing mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Activate methodology, SAP Transformation Navigator, SAP Cloud ALM program management documentation.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: workstream domain(s) affected (S/4HANA conversion / BTP platform / integration / security / data migration / change management) and specific triage finding(s).
- **Refusal / escalation triggers**: if live project tool access or SAP Cloud ALM data is required to complete the triage, state that clearly and do not proceed.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
