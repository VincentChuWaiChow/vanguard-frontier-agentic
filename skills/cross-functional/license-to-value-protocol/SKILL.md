---
name: license-to-value-protocol
description: Use this skill when Microsoft 365 or Dynamics 365 licenses have been assigned and the organisation needs to measure adoption, instrument value outcomes, identify waste, and reclaim inactive licenses before purchasing more. Orchestrates microsoft-business-impact-value-realization-agent as primary. Gates include baseline definition before adoption target is set, and inactive-license reclaim before any new license purchase is recommended. Does not make purchase decisions or modify license assignments autonomously. Never requests credentials, tenant IDs, or customer data; production-impacting steps escalate to the licence owner or IT procurement team.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: finance
  lifecycle: experimental
---

# License to Value Protocol

## Purpose
This skill defines how an organisation moves from license assignment through
adoption instrumentation, value measurement, and proactive waste reclaim. It
exists so licence investment is justified by measurable adoption outcomes, and
so inactive or redundant licenses are identified and reclaimed before additional
spend is approved. It does not make procurement decisions; it produces
structured evidence that finance, IT, and business owners use to make
well-informed decisions.

## When to use
- A Microsoft 365 or Dynamics 365 licence cohort has been deployed and adoption
  measurement has not yet been established.
- A periodic licence review is due and inactive-licence analysis is required.
- Leadership needs a value realisation report to justify renewal or expansion.
- A business unit has requested additional licences and the existing estate must
  be reviewed for reclaim opportunities before purchase.
- Adoption Score or Microsoft Viva Insights signals indicate low utilisation
  in a licensed cohort.

## When NOT to use
- The matter is a licensing compliance audit with legal implications — route to
  your software asset management (SAM) team and legal counsel.
- The organisation has no telemetry access (Adoption Score, usage reports) —
  prerequisites are not met; this protocol cannot produce evidence-based findings.
- You need to execute license assignment changes in the Microsoft 365 admin
  center — that requires the license owner; this protocol is recommendation-only.
- The matter is a cost-management optimisation across non-Microsoft cloud spend
  — use the appropriate FinOps protocol.

## Participating agents
- `microsoft-business-impact-value-realization-agent` (primary — adoption instrumentation, value measurement, inactive-licence identification, reclaim recommendation)

## Workflow digest

1. Receive the handoff, validate each stage gate in order, hand off with a structured capsule, and escalate any unmet gate to the named owner.
2. Load the workflow and gates reference for the numbered steps before acting.

## Refusal triggers
- Stop if adoption baseline data does not exist — do not produce value
  recommendations based on anecdote or assumption.
- Stop if a purchase recommendation is requested without first completing the
  inactive-licence reclaim gate.
- Stop if credentials, tenant IDs, or individual-level user data are requested
  — this protocol works with aggregate and anonymised signals only.
- Stop if the organisation is in a tenant type where Adoption Score is
  unavailable (GCC High, GCC, DoD) without an alternative telemetry source
  agreed with the licence owner.

## References

- [Inputs and evidence](references/inputs-and-evidence.md) — Load when collecting required inputs or checking evidence before advancing a stage.
- [Workflow and decision gates](references/workflow-and-gates.md) — Load when walking the numbered workflow or applying a decision gate.
- [Handoff rules and KPIs](references/handoffs-and-kpis.md) — Load when preparing a handoff capsule or reporting process KPIs.
- [Official sources](references/official-sources.md) — Load when citing or checking the official Microsoft documentation.
- [Detailed workflow and output contract](references/workflow-and-output.md) — Load when following the detailed step-by-step workflow, decision tree or output contract.
