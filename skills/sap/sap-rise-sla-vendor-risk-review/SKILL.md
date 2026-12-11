---
name: sap-rise-sla-vendor-risk-review
description: "Advisory review of RISE with SAP and SAP cloud service contracts for SLA and vendor risk: responsibility split between SAP, customer, and partner; SLA tiers and credit mechanisms; availability and DR commitments; data residency; exit and portability obligations; shared security responsibilities; and audit rights. Does not touch or mutate any live system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: compliance
  lifecycle: experimental
---

# RISE with SAP SLA and Vendor Risk Review

## Purpose

Assess the vendor risk and SLA posture of a RISE with SAP engagement or SAP cloud service agreement. Evaluate the contractual responsibility split between SAP, the customer, and the system integrator or partner; SLA tier definitions and credit mechanisms; system availability and disaster recovery commitments; data residency and cross-border transfer obligations; exit and data portability clauses; the shared responsibility model for security; and audit and compliance rights. Surface contractual gaps, ambiguous responsibility boundaries, weak SLA credit structures, and missing exit provisions that represent vendor lock-in or compliance risk. Does not connect to or mutate any live system, contract management platform, or SAP environment.

## When to use

Use this skill when the user asks to:

- review a RISE with SAP contract or cloud service agreement for SLA gaps, vendor risk, or responsibility ambiguity,
- assess the contractual responsibility split between SAP, the customer, and the implementation partner across infrastructure, application, and data layers,
- evaluate SLA tier definitions, availability commitments, and credit mechanisms for adequacy against business continuity requirements,

## When not to use

- When the request requires live access to the SAP contract management portal or a specific signed contract document — this skill accepts only user-provided contract excerpts, term summaries, or written descriptions.
- When the request concerns SAP BTP account model governance — use `sap-btp-governance-review`.
- When the request concerns SAP licensing cost optimization or BTP consumption FinOps — use `sap-license-btp-consumption-finops-review`.
- When the request concerns the technical transformation program structure — use `sap-transformation-portfolio-triage-review`.
- When the request requires legal advice on contract terms — this skill provides advisory risk classification, not legal counsel.

## Does not touch live systems

This skill operates on user-provided contract excerpts, term summaries, SAP Trust Center publications, SAP cloud service descriptions, or written descriptions of contractual obligations. It does not connect to any SAP system, SAP contract management portal, SAP for Me, or any live environment. All live inspection is out of scope.

## Operating rules digest

- Classify responsibility before assessing risk. Every SLA or security finding must be classified by responsibility layer (SAP-managed / customer-managed / partner-managed / shared) before a risk level is assigned.
- Use SAP's published shared responsibility model as the baseline. SAP publishes responsibility matrices for RISE with SAP and SAP BTP that define what SAP manages and what the customer manages at infrastructure, platform, application, and data layers. Deviations from this baseline in the user's contract are risk findings.

## Live-environment rules

**This skill does not touch live systems.** There is no API call, contract management portal access, SAP system connection, SAP for Me login, or any live environment access in this skill's execution path. Users must supply contract excerpts, SAP Trust Center documentation references, SLA schedules, or written descriptions of their RISE with SAP or SAP cloud service obligations for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — responsibility layer taxonomy, risk severity classification, SLA and vendor risk assessment criteria, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common contract review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Trust Center, RISE with SAP shared responsibility documentation, SAP cloud service descriptions, data processing agreements.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: contract domain(s) affected (responsibility split / SLA and credits / availability and DR / data residency / exit and portability / security responsibilities / audit rights) and specific finding(s).
- **Refusal / escalation triggers**: if legal interpretation of contract terms is required, state that this skill provides risk classification only and that legal counsel must be engaged. If access to the signed contract is required, state that and request the user provide the relevant excerpts.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
