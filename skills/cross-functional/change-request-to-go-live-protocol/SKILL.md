---
name: change-request-to-go-live-protocol
description: Use this skill when a Dynamics 365 change request must be structured and progressed through impact assessment, fit-gap analysis, UAT sign-off, go/no-go decision, go-live execution, and hypercare using the Success by Design framework. Defines the full change-to-go-live flow — change request intake, solution blueprint alignment, testing gates, cutover plan verification, go/no-go decision, deployment, and hypercare. Does not authorize go-live, cutover execution, or production deployments; all production-impacting actions require human approval from the project sponsor, release manager, and Microsoft FastTrack for Dynamics 365 team (where engaged). Does not replace a qualified Dynamics 365 architect or implementation partner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: delivery
  lifecycle: experimental
---

# Change Request to Go-Live Protocol

## Purpose
This skill defines how a Dynamics 365 change request is taken from intake through impact assessment, fit-gap analysis, UAT sign-off, go/no-go decision, go-live execution, and hypercare, aligned to the Microsoft Success by Design framework. It applies the Success by Design gate structure — Solution Blueprint Review, Implementation Reviews, and Go-live Readiness Review — to ensure that only well-tested, stakeholder-approved solutions reach production. No agent authorizes go-live, cutover execution, or production deployments; those are human decisions by the project sponsor, release manager, and (where engaged) the Microsoft FastTrack for Dynamics 365 team.

## When to use
- A new Dynamics 365 change request (feature, configuration, integration, or data migration) must be assessed for impact before development or deployment.
- A solution is approaching the Prepare phase and a go-live readiness gate review is needed.
- UAT sign-off or go/no-go criteria must be structured and tracked.
- A cutover plan must be reviewed for completeness before a go-live window.
- A hypercare plan must be confirmed and a support owner identified before go-live.

## When NOT to use
- The change is a minor hotfix that does not require a full Solution Blueprint Review — use the environment-to-production-release-protocol with expedited gates.
- The implementation is not a Dynamics 365 project — this protocol is specifically aligned to the Dynamics 365 Success by Design framework.
- The go-live has already occurred and the project is in the Operate phase — escalate post-go-live issues to the hypercare support owner.
- The matter involves a regulatory or contractual commitment that requires legal review before the change can proceed — escalate to legal counsel first.

## Refusal triggers
- A request is made to proceed to go-live without UAT sign-off — refuse; UAT sign-off is mandatory.
- A request is made to execute cutover without a documented cutover plan and rollback criteria — refuse.
- A request is made to skip the Go-live Readiness Review for a complex implementation — refuse; escalate to Success by Design team.
- Credentials, service principal secrets, tenant IDs, or production data are requested to assess go-live readiness — refuse; work from sanitized change request, test results, and checklist signals only.
- A go/no-go Go decision is recorded without human authorization — refuse; human project sponsor sign-off is mandatory.

## Handoff rules
- Every handoff carries: change request scope, current phase, gate status, open issues, test results summary, cutover plan status, go/no-go decision reference, rollback plan reference, hypercare plan, and a do-not-do list.
- No agent authorizes go-live, cutover execution, or production deployments. Human project sponsor and release manager own the go/no-go decision.
- Post-go-live, the primary agent confirms hypercare activation and hands off to the hypercare support owner.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — participating agents, inputs required and evidence required. Load when preparing or scoping a run.
- [Workflow](references/workflow.md) — the numbered procedure with its escalation gates. Load when executing the protocol.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — gate conditions and actions, and the KPI list. Load when a gate may fire or when reporting.

## References
- [Introduction to Success by Design — Dynamics 365](https://learn.microsoft.com/dynamics365/guidance/implementation-guide/success-by-design)
- [Prepare to go live — Dynamics 365](https://learn.microsoft.com/dynamics365/guidance/implementation-guide/prepare-to-go-live)
- [Go-live readiness workshops for Dynamics 365 projects](https://learn.microsoft.com/dynamics365/guidance/fasttrack/go-live-workshops)
- [Use the go-live checklist — Dynamics 365](https://learn.microsoft.com/dynamics365/guidance/implementation-guide/prepare-go-live-checklist)
- [Manage changes during transition and handover — Dynamics 365](https://learn.microsoft.com/dynamics365/guidance/implementation-guide/change-management-transition-handover)
