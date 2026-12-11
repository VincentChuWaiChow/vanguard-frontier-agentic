---
name: order-to-cash-protocol
description: Use this skill to coordinate the order-to-cash process across Dynamics 365 Supply Chain Management, Finance, and Sales, covering confirmed order through fulfillment, invoicing, accounts receivable, and cash collection. It defines stage ownership, gate conditions, agent handoff rules, and escalation triggers for the post-order revenue cycle. The skill does not execute system transactions, approve credit changes, post invoices, or make collection decisions; all production-impacting steps are escalated to the relevant specialist agent or human owner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: operational
  lifecycle: experimental
---

# Order-to-Cash Protocol

## Purpose
This skill coordinates the order-to-cash (O2C) end-to-end process in Microsoft Dynamics 365 environments. Starting from a confirmed sales order, it orchestrates order management, inventory fulfillment, shipment, invoicing, accounts receivable, and cash collection. The protocol aligns d365-supply-chain-plan-to-produce-agent (fulfillment), d365-finance-close-to-report-agent (invoicing and AR), and d365-sales-revenue-operations-agent (sales performance and customer communication). It does not give business or financial advice; all recommendations are subject to human owner confirmation.

## When to use
- A confirmed sales order must progress through fulfillment, invoicing, and payment collection.
- Multiple Dynamics 365 modules are involved and cross-agent coordination is required.
- An accounts receivable aging item needs coordinated follow-up between Sales and Finance.
- A return, credit memo, or dispute requires orchestrated handling across Supply Chain and Finance.
- A post-order cash flow analysis or DSO escalation requires cross-domain visibility.

## When NOT to use
- The opportunity has not yet been converted to a confirmed order — use the lead-to-cash-protocol or prospect-to-quote process instead.
- The matter is confined entirely to accounts payable or procurement — use procure-to-pay-protocol.
- Direct live-order configuration or system transaction execution is required — escalate to the relevant specialist.
- The matter involves revenue recognition complexity at contract inception — use lead-to-cash-protocol first.

## Participating agents
- d365-supply-chain-plan-to-produce-agent — owns order fulfillment, picking, packing, and shipment
- d365-finance-close-to-report-agent — owns invoicing, accounts receivable, collections, and cash application
- d365-sales-revenue-operations-agent — owns sales order policies, customer communication, and sales performance analysis

## Workflow digest

1. Receive the handoff, validate each stage gate in order, hand off with a structured capsule, and escalate any unmet gate to the named owner.
2. Load the workflow and gates reference for the numbered steps before acting.

## Refusal triggers
- Live transaction execution is requested without human confirmation — refuse and escalate.
- Credit hold override is requested without documented approval — refuse.
- Customer PII, payment details, or bank account data are present in any input — stop; redact and escalate.
- An invoice is requested to be posted with unresolved line discrepancies — refuse.
- A write-off or bad-debt decision is requested — escalate to finance owner; do not decide unilaterally.

## References

- [Inputs and evidence](references/inputs-and-evidence.md) — Load when collecting required inputs or checking evidence before advancing a stage.
- [Workflow and decision gates](references/workflow-and-gates.md) — Load when walking the numbered workflow or applying a decision gate.
- [Handoff rules and KPIs](references/handoffs-and-kpis.md) — Load when preparing a handoff capsule or reporting process KPIs.
- [Official sources](references/official-sources.md) — Load when citing or checking the official Microsoft documentation.
- [Detailed workflow and output contract](references/workflow-and-output.md) — Load when following the detailed step-by-step workflow, decision tree or output contract.
