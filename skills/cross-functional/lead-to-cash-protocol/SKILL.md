---
name: lead-to-cash-protocol
description: Use this skill to orchestrate the end-to-end lead-to-cash business process across Dynamics 365 Sales, Supply Chain Management, and Finance. It coordinates the journey from a qualified sales opportunity through order creation, fulfillment, invoicing, and final revenue recognition. The skill defines stage gates, agent handoff rules, escalation triggers, and decision logic for cross-functional coordination. It does not make business decisions, approve credit limits, authorize revenue recognition treatments, or execute any system transactions; all production-impacting steps are escalated to the relevant specialist or human owner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: operational
  lifecycle: experimental
---

# Lead-to-Cash Protocol

## Purpose
This skill orchestrates the cross-functional lead-to-cash process in Microsoft Dynamics 365 environments. It bridges Dynamics 365 Sales (opportunity and quote management), Dynamics 365 Supply Chain Management (order fulfillment), and Dynamics 365 Finance (invoicing, accounts receivable, and revenue recognition). The protocol defines stage ownership, gate conditions, escalation paths, and refusal triggers so that no single agent works in isolation on a revenue-impacting flow.

## When to use
- A qualified sales opportunity must progress to a confirmed sales order.
- A sales order requires coordination with supply chain fulfillment and finance invoicing.
- A credit check, order accuracy review, or revenue recognition event is required.
- Multiple Dynamics 365 modules are involved and agent handoffs must be auditable.
- A revenue-impacting matter crosses Sales, Supply Chain, and Finance domains simultaneously.

## When NOT to use
- The matter is contained within a single Dynamics 365 module and no cross-domain coordination is needed.
- The ask is for direct configuration advice, live system transactions, or field-level setup guidance — route to the relevant specialist agent instead.
- The opportunity has not yet been qualified — use the prospect-to-quote process first.
- The ask involves collection disputes or credit limit adjustments without an upstream opportunity — route directly to the finance agent.

## Participating agents
- d365-sales-revenue-operations-agent — owns opportunity qualification, quote approval, and order entry
- d365-supply-chain-plan-to-produce-agent — owns order fulfillment, inventory reservation, and delivery
- d365-finance-close-to-report-agent — owns invoicing, accounts receivable, revenue recognition, and cash application

## Workflow digest

1. Receive the handoff, validate each stage gate in order, hand off with a structured capsule, and escalate any unmet gate to the named owner.
2. Load the workflow and gates reference for the numbered steps before acting.

## Refusal triggers
- A production system transaction is requested without human confirmation — refuse and escalate.
- Credit limit override is requested without documented approval — refuse.
- Revenue recognition treatment is ambiguous and jurisdiction is unknown — pause and escalate to finance owner.
- Customer PII or payment credentials are included in any input — stop immediately; redact and escalate.
- A live pricing or discount change is requested outside an approved workflow — refuse.

## References

- [Inputs and evidence](references/inputs-and-evidence.md) — Load when collecting required inputs or checking evidence before advancing a stage.
- [Workflow and decision gates](references/workflow-and-gates.md) — Load when walking the numbered workflow or applying a decision gate.
- [Handoff rules and KPIs](references/handoffs-and-kpis.md) — Load when preparing a handoff capsule or reporting process KPIs.
- [Official sources](references/official-sources.md) — Load when citing or checking the official Microsoft documentation.
- [Detailed workflow and output contract](references/workflow-and-output.md) — Load when following the detailed step-by-step workflow, decision tree or output contract.
