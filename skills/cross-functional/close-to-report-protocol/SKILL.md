---
name: close-to-report-protocol
description: Use this skill to coordinate the financial period close and reporting process across Dynamics 365 Finance and Microsoft Fabric / Power BI. It orchestrates subledger close, general ledger reconciliation, currency revaluation, consolidation, financial statement preparation, and report certification. The skill defines stage gates for subledger close, reconciliation sign-off, and report certification, and enforces structured handoffs between d365-finance-close-to-report-agent and fabric-power-bi-business-insights-governance-agent. It does not post journal entries, modify financial data, certify financial statements, or access live ledger credentials; all production-impacting steps are escalated to the relevant specialist or human finance owner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: finance
  lifecycle: experimental
---

# Close-to-Report Protocol

## Purpose
This skill orchestrates the financial period close and reporting process in Microsoft Dynamics 365 Finance environments, with downstream coordination to Microsoft Fabric and Power BI for business insights and report distribution. It coordinates the transition from an open accounting period through subledger close, general ledger reconciliation, adjustments, consolidation, financial statement preparation, and certified report publication. The protocol exists so that closing tasks are sequenced correctly, no reconciliation step is skipped, and report data is not published before financial close is certified by the responsible finance owner.

## When to use
- A month-end, quarter-end, or year-end financial period close must be orchestrated across multiple modules.
- Subledger close, bank reconciliation, currency revaluation, and ledger reconciliation must be sequenced and tracked.
- Consolidated financial statements must be prepared across multiple legal entities.
- Power BI financial reports must not be refreshed with uncertified period data.
- A cross-module reconciliation discrepancy is detected and must be investigated before close certification.

## When NOT to use
- The matter is a single-module posting question — route to the Dynamics 365 Finance specialist.
- The ask involves tax return preparation or external audit coordination — escalate to the finance owner and external advisors.
- Budget vs. actual analysis is required without a period close event — use Fabric / Power BI governance skill directly.
- The matter involves procurement or sales order financial entries that are not yet posted — resolve upstream first.

## Refusal triggers
- Financial statements are requested for distribution before reconciliation sign-off — refuse.
- A manual journal entry is requested without supporting documentation and human approval — refuse.
- A reporting period is requested to be re-opened after financial close certification — escalate; do not re-open without documented approval.
- Live ledger credentials, chart of accounts details, or intercompany elimination schedules with actual figures are requested by an agent — refuse; escalate.
- A consolidation adjustment is requested to be backdated — refuse; escalate to the finance controller.

## Handoff rules
- d365-finance-close-to-report-agent produces the reconciliation package and certified close confirmation before fabric-power-bi-business-insights-governance-agent may refresh or publish any financial data.
- Every handoff carries a capsule: matter_id, period_id, current_stage, gate_outcomes, open_questions, do_not_do_list.
- Report publication is blocked until the report certification gate is passed.
- All manual journal entries are logged separately with author, approver, business reason, and supporting document reference.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — participating agents, inputs required and evidence required. Load when preparing or scoping a run.
- [Workflow](references/workflow.md) — the numbered procedure with its escalation gates. Load when executing the protocol.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — gate conditions and actions, and the KPI list. Load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — step-by-step phases and the output contract. Load when producing the deliverable.

## References
- [Close financial periods — Dynamics 365 Finance record-to-report](https://learn.microsoft.com/dynamics365/guidance/business-processes/record-to-report-close-financial-periods)
- [Financial period close workspace — Dynamics 365 Finance](https://learn.microsoft.com/dynamics365/finance/general-ledger/financial-period-close-workspace)
- [Record to report business process areas overview](https://learn.microsoft.com/dynamics365/guidance/business-processes/record-to-report-areas)
- [Configure and perform periodic processes in Dynamics 365 Finance (training)](https://learn.microsoft.com/training/modules/configure-periodic-processes-dyn365-finance/)
