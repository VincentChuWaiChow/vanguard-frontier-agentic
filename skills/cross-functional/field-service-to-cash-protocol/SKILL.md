---
name: field-service-to-cash-protocol
description: Use this skill to orchestrate the field service to cash process (service to deliver) across Dynamics 365 Field Service and Dynamics 365 Finance, covering work order creation through service delivery, parts and inventory consumption, invoicing, and accounts receivable settlement. The skill defines stage gates, agent handoff rules, and escalation triggers so that service work is verified before invoicing, inventory is accurately consumed, and revenue is recognized correctly. It does not create or modify work orders, post invoices, approve service completions, or access field engineer credentials; all production-impacting steps are escalated to the relevant specialist or human owner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: operational
  lifecycle: experimental
---

# Field Service to Cash Protocol

## Purpose
This skill orchestrates the field service to cash process (referred to as "service to deliver" in the Microsoft Dynamics 365 business process catalog) in Dynamics 365 environments. It coordinates Dynamics 365 Field Service (work order management, scheduling, service delivery, and inventory consumption) with Dynamics 365 Finance (invoicing, accounts receivable, and cash application). The protocol ensures that service is verified as delivered before invoicing, that parts consumed are accurately recorded against inventory, and that revenue is recognized in the correct period. It does not give field service configuration or financial accounting advice; all recommendations are subject to human owner confirmation.

## When to use
- A field service work order must progress from creation through scheduling, delivery, parts consumption, invoicing, and payment.
- Inventory consumed during field service must be reconciled with accounts in Dynamics 365 Finance.
- A service agreement with recurring invoicing requires coordination between Field Service and Finance.
- A work order completion must be verified before an invoice is generated or posted.
- A cross-module discrepancy between field service actuals and financial postings needs investigation.

## When NOT to use
- The matter is confined entirely to work order scheduling with no financial impact — route to the Field Service specialist.
- The matter involves project-based billing from Dynamics 365 Project Operations — use the appropriate project-to-profit process.
- The matter is a warranty claim or service contract renewal without an active work order — escalate to the Field Service and finance owners.
- Direct Field Service or Finance configuration is required — route to the relevant specialist agent.

## Refusal triggers
- Invoice is requested for a work order that is not yet marked as "Complete" — refuse.
- Inventory adjustment is requested without a corresponding work order consumption record — refuse.
- Customer PII, field technician credentials, or service agreement financial terms are included in any input — stop; redact and escalate.
- A live invoice or AR entry modification is requested without human authorization — refuse.
- A backdated work order completion or invoice date is requested — refuse; escalate to the field service and finance owners.

## Handoff rules
- d365-field-service-to-cash-agent provides a work order actuals summary (labor, parts, travel) to d365-finance-close-to-report-agent before any invoice is created.
- Every handoff carries a capsule: matter_id, work_order_id, current_stage, gate_outcomes, open_questions, do_not_do_list.
- No invoice is posted without a verified work order completion record.
- All escalations are logged with trigger, timestamp, and receiving owner.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — participating agents, inputs required and evidence required. Load when preparing or scoping a run.
- [Workflow](references/workflow.md) — the numbered procedure with its escalation gates. Load when executing the protocol.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — gate conditions and actions, and the KPI list. Load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — step-by-step phases and the output contract. Load when producing the deliverable.

## References
- [Service to deliver end-to-end overview — Dynamics 365](https://learn.microsoft.com/dynamics365/guidance/business-processes/service-to-cash-areas-overview)
- [Overview of Dynamics 365 Field Service](https://learn.microsoft.com/dynamics365/field-service/overview)
- [Set up agreements to automatically generate invoices — Dynamics 365 Field Service](https://learn.microsoft.com/dynamics365/field-service/set-up-agreements-invoices)
- [Streamline service delivery and invoicing — service to deliver end-to-end](https://learn.microsoft.com/dynamics365/guidance/business-processes/service-to-cash-introduction)
