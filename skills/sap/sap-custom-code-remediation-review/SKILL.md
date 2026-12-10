---
name: sap-custom-code-remediation-review
description: Review custom ABAP code remediation plans and ATC findings for S/4HANA readiness. Assesses SAP simplification item violations, ABAP Test Cockpit results using S/4HANA readiness check variants, custom code migration app output, deprecated API usage, replacement API mapping, and clean-core alignment of proposed remediation paths. Advisory only — does not access or modify live SAP systems.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: architecture
  lifecycle: experimental
---

# SAP Custom Code Remediation Review

## Purpose

Review the remediation approach for custom ABAP code against SAP S/4HANA compatibility and clean core requirements. Assess ABAP Test Cockpit (ATC) findings using the S/4HANA readiness check variant, interpret custom code migration app output, classify deprecated API usage and its replacement path, evaluate custom code migration plans against SAP simplification item requirements, and validate that proposed remediation paths align with clean core principles. Does not access, run, or modify live SAP systems.

## When to use

Use this skill when the user asks to:

- review ATC (ABAP Test Cockpit) findings from the S/4HANA readiness check variant (e.g., `SCI_ABAP_CLOUD_READINESS`, `SCI_S4HANA_READINESS`) and classify findings by severity and remediation action,
- assess the output of the SAP Custom Code Migration App (transaction `SYCM`) or equivalent tooling for a set of ABAP custom objects,
- identify which deprecated SAP APIs, function modules, tables, or structures a custom ABAP program uses and what the supported replacement is,

## When not to use

- When the user needs a broader clean core extensibility assessment (BAdIs, RAP business objects, key-user extensibility) — use `sap-clean-core-debt-review`.
- When the user needs a transformation strategy assessment (brownfield vs greenfield, SAP Activate phase alignment) — use `sap-s4hana-transformation-architecture-review`.
- When the user needs live system enumeration of custom objects — use `sap-live-readonly-landscape-discovery` first, then return here for advisory review.
- When the user needs ABAP Cloud RAP modeling guidance — use `sap-abap-cloud-rap-review`.

## Does not touch live systems

This skill operates on user-provided ATC result exports, custom code migration app reports, ABAP program source code, object lists, or written descriptions of custom code patterns. It does not connect to any SAP ABAP system, run ATC checks, execute SE38/SE84/SYCM transactions, or access the SAP API Business Hub programmatically. All live enumeration must be provided by the user.

## Operating rules digest

- Do not fabricate ATC finding counts or severity levels. Only classify findings the user has provided from their actual ATC export or custom code migration app output.

## Live-environment rules

**This skill does not touch live systems.** There is no credential, API call, RFC connection, or ABAP system access in this skill's execution path. Users must supply ATC exports, SYCM output, ABAP program source, or written descriptions of custom objects for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — ATC finding taxonomy, remediation decision tree, deprecated API replacement patterns, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common remediation mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP ATC, custom code migration, S/4HANA simplification items, ABAP Cloud, deprecated API documentation.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

Return, at minimum: problem classification, evidence used, risk level, recommended action, refusal / escalation triggers, business impact and next verification step.
- **Refusal / escalation triggers**: if live object enumeration is required, redirect to `sap-live-readonly-landscape-discovery`; if replacement API release contract needs verification, direct to SAP API Business Hub.
