---
name: procure-to-pay-protocol
description: Use this skill to orchestrate the procure-to-pay (source-to-pay) process across Dynamics 365 Supply Chain Management, Finance, and compliance-aware separation-of-duties governance. It coordinates the journey from purchase requisition through purchase order approval, goods or services receipt, vendor invoice processing, and payment settlement. The skill enforces segregation-of-duties gates on purchase order approval, defines agent handoff rules, and escalates SoD conflicts to d365-security-sod-governance-agent. It does not approve purchase orders, release vendor payments, override procurement policies, or access vendor credentials; all production-impacting steps are escalated to the relevant specialist or human owner.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: operational
  lifecycle: experimental
---

# Procure-to-Pay Protocol

## Purpose
This skill orchestrates the end-to-end procure-to-pay (P2P) / source-to-pay (S2P) business process in Microsoft Dynamics 365 environments. It coordinates Dynamics 365 Supply Chain Management (requisitions, purchase orders, and goods receipt), Dynamics 365 Finance (vendor invoice processing and payment), and Dynamics 365 security and compliance governance (segregation of duties on PO approval). The protocol ensures that no single agent approves, receives, and pays for the same purchase, and that SoD violations are identified and escalated before they reach the general ledger.

## When to use
- A purchase requisition must be evaluated, converted to a PO, approved, and tracked through receipt and payment.
- A vendor invoice must be matched to a PO and goods receipt before payment is released.
- A segregation-of-duties concern exists on a PO approval workflow.
- Multiple Dynamics 365 modules are involved and cross-agent coordination is required.
- A procurement compliance review is needed before a vendor payment run.

## When NOT to use
- The matter is confined to sales order fulfillment — use order-to-cash-protocol.
- Direct configuration of Dynamics 365 procurement workflows is required — route to the supply chain specialist.
- The matter is a vendor master data change — escalate to the supply chain specialist and finance owner.
- The ask is for strategic sourcing or vendor selection advice without an active procurement request.

## Participating agents
- d365-supply-chain-plan-to-produce-agent — owns purchase requisitions, purchase orders, and goods/services receipt
- d365-finance-close-to-report-agent — owns vendor invoice processing, accounts payable, and payment settlement
- d365-security-sod-governance-agent — reviews and flags segregation-of-duties violations on PO approval workflows

## Workflow digest

1. Receive the handoff, validate each stage gate in order, hand off with a structured capsule, and escalate any unmet gate to the named owner.
2. Load the workflow and gates reference for the numbered steps before acting.

## Refusal triggers
- PO approval is requested for a person who also raised the requisition — refuse; escalate SoD violation.
- Vendor payment is requested without a matched invoice and goods receipt — refuse.
- Vendor credentials, banking details, or PII are included in any input — stop; redact and escalate.
- A purchase order is requested to be back-dated — refuse; escalate to compliance owner.
- An invoice is requested to be paid without three-way match and no documented exception approval — refuse.

## References

- [Inputs and evidence](references/inputs-and-evidence.md) — Load when collecting required inputs or checking evidence before advancing a stage.
- [Workflow and decision gates](references/workflow-and-gates.md) — Load when walking the numbered workflow or applying a decision gate.
- [Handoff rules and KPIs](references/handoffs-and-kpis.md) — Load when preparing a handoff capsule or reporting process KPIs.
- [Official sources](references/official-sources.md) — Load when citing or checking the official Microsoft documentation.
- [Detailed workflow and output contract](references/workflow-and-output.md) — Load when following the detailed step-by-step workflow, decision tree or output contract.
