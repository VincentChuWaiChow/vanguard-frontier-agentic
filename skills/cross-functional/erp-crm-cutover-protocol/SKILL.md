---
name: erp-crm-cutover-protocol
description: Use this skill when a Dynamics 365 ERP or CRM implementation is approaching go-live and must progress through mock migration, data reconciliation, cutover runbook execution, rollback testing, and the Success by Design go-live gate before production switchover. Orchestrates d365-data-migration-cutover-agent as primary, d365-success-by-design-governance-agent for SbD gate sign-off, and d365-security-sod-governance-agent for separation-of-duties validation. Gates include reconciliation sign-off, rollback readiness, and SbD go-live gate. Never makes the go/no-go decision autonomously; all production-impacting steps require human owner and Microsoft FastTrack confirmation where applicable.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: data
  lifecycle: experimental
---

# ERP / CRM Cutover Protocol

## Purpose
This skill defines the controlled sequence for taking a Dynamics 365 ERP or CRM
implementation from pre-production readiness through mock migration, data
reconciliation, runbook execution, rollback validation, and the Success by
Design (SbD) go-live gate to production go-live. It exists so that no cutover
proceeds without tested rollback paths, reconciled data, and explicit stakeholder
sign-off at each gate. It does not execute migration scripts or production
deployments; it structures the process so human owners can make well-informed
go/no-go decisions.

## When to use
- A Dynamics 365 Finance, Supply Chain Management, Customer Engagement, or
  Business Central implementation is entering the Prepare phase and a cutover
  plan must be validated.
- A mock cutover has been completed and reconciliation findings must be reviewed
  before the real cutover is authorised.
- An organisation needs to confirm SbD go-live gate criteria before requesting
  Microsoft FastTrack go-live readiness review.
- An existing production environment must be refreshed or migrated to a new
  release and cutover risk must be assessed.

## When NOT to use
- The go-live has already completed and this is post-go-live hypercare support
  — use the hypercare support runbook instead.
- The migration involves a third-party ERP not on the Dynamics 365 platform —
  this protocol is scoped to Dynamics 365.
- You need live production database or environment access to execute migration
  scripts — that requires the infrastructure owner; this protocol is
  recommendation-only.

## Refusal triggers
- Stop if no successful mock cutover has been completed — do not recommend
  production go-live without at least one successful rehearsal.
- Stop if reconciliation sign-off has not been obtained from the data owner.
- Stop if the rollback plan is untested or the rollback window exceeds what
  the business can tolerate.
- Stop if SbD blocking issues are unresolved — do not substitute judgement
  for the SbD gate process.
- Stop if credentials, production org IDs, or customer data are requested
  as inputs to this protocol — refuse and escalate.

## Handoff rules
- All handoffs carry: project_id, skill_id, skill_version, invoked_by,
  gate_status, open_issues, rollback_status, sbd_verdict, do_not_do_list.
- Human go/no-go decisions are always documented with decision-maker name,
  date, and statement of accepted risk.
- SbD gate sign-off from d365-success-by-design-governance-agent is the
  minimum required before any production cutover recommendation.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — load when preparing or scoping a run.
- [Workflow](references/workflow.md) — load when executing the protocol steps.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — load when producing the deliverable.
- [Official sources](references/official-sources.md) — load when citing or verifying against vendor documentation.
