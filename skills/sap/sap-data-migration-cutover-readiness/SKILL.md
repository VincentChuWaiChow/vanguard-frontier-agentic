---
name: sap-data-migration-cutover-readiness
description: Review data migration and cutover READINESS for an SAP S/4HANA transformation. Assesses SAP Migration Cockpit approach, data quality and validation gate completeness, mock run results, cutover plan structure, rollback and fallback viability, reconciliation strategy, and go/no-go criteria. Advisory only — never executes migration, cutover, or any live data movement. Use when assessing whether a program is ready to proceed to cutover, not when executing one.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: delivery
  lifecycle: experimental
---

# SAP Data Migration and Cutover Readiness Review

## Purpose

Assess whether an SAP S/4HANA transformation program is ready to proceed to data migration execution and system cutover. Review the SAP Migration Cockpit (LTMC/LTMOM) approach and migration object scope, evaluate data quality and validation gate completeness, interpret mock run results and open issues, assess cutover plan structure and sequencing, evaluate rollback and fallback plan viability, review reconciliation strategy and sign-off process, and validate that go/no-go criteria are formally defined and measurable. This is an advisory readiness review. It does not execute, trigger, or assist in executing any data migration, cutover action, or live system change.

## When to use

Use this skill when the user asks to:

- assess whether the data migration approach (SAP Migration Cockpit, LTMC, LTMOM, or third-party ETL) is correctly scoped and configured for their S/4HANA transformation,
- review data quality results from extraction, validation, or mock migration runs and classify open data quality issues by severity,
- evaluate the completeness of cutover plan documentation: task list, sequencing, duration estimates, responsible parties, and dependency mapping,

## When not to use

- When the user wants to execute a data migration or cutover — this skill does not assist with execution. A separate guarded live-execution agent would be required for that purpose.
- When the user needs a transformation strategy assessment (brownfield vs greenfield) — use `sap-s4hana-transformation-architecture-review`.
- When the user needs custom code remediation review — use `sap-custom-code-remediation-review`.
- When the user needs live transport management — use `sap-guarded-transport-import`.
- When live system discovery is needed to enumerate migration objects or open cutover tasks — use `sap-live-readonly-landscape-discovery` first.

## Advisory-only boundary — explicitly stated

**This skill does not execute, trigger, or assist in executing any data migration, cutover, or live system change.** It does not:
- connect to any SAP system, LTMC/LTMOM session, or Migration Cockpit tenant,
- trigger migration runs, transformation jobs, staging table loads, or cutover scripts,
- approve, authorize, or initiate go/no-go decisions for live cutovers,
- access production data, financial records, or business partner master data.

All readiness assessment is based on documentation, mock run reports, cutover plan documents, and data quality validation outputs supplied by the user. Live cutover execution is a risk-critical mutating operation that requires a separate, explicitly guarded execution skill with approval gates and rollback controls.

## Operating rules digest

- Do not fabricate mock run statistics or data quality metrics. Only classify findings the user has provided from their actual mock run reports or validation outputs.

## Live-environment rules

**This skill does not touch live systems.** There is no credential, API call, RFC connection, LTMC session, or SAP system access in this skill's execution path. Users must supply mock run reports, cutover plan documents, data quality outputs, and written descriptions of their migration approach and readiness status for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — readiness gate taxonomy, assessment dimensions, cutover plan evaluation criteria, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common readiness assessment mistakes, advisory boundary enforcement, when to push back.
- [Official sources](references/official-sources.md) — SAP Migration Cockpit, LTMC/LTMOM, SAP Activate cutover methodology, data validation and reconciliation guidance.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

Return, at minimum: problem classification, evidence used, risk level, recommended action, refusal / escalation triggers, business impact and next verification step.
- **Refusal / escalation triggers**: refuse to assess execution readiness if no mock run results are available; escalate to live system discovery if migration object inventory is unknown; do not provide execution guidance under any circumstances.
