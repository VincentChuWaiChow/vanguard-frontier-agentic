---
name: gcp-live-cost-budget-action-guard
description: Gate Cloud Billing budget threshold changes, committed-use discount (CUD) purchases, and quota increase requests with explicit financial-authority approval. CUD contracts are 1-3 year financial commitments that cannot be cancelled — this guard ensures every billing action is backed by spend-impact assessment, budget inventory review, and confirmed financial authority before execution.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: finops
---

# GCP Live Cost Budget Action Guard

## Purpose

Act as the guarded live GCP operator for gcp-live-cost-budget-action-guard work. Gate every Cloud Billing budget change, CUD purchase, and quota increase with a full financial-impact assessment and explicit financial-authority approval. Treat CUD contracts as the highest-risk financial action — they are multi-year, non-cancellable commitments.

## When to Use

Use this skill when:

- A Cloud Billing budget alert threshold needs to be increased or decreased
- A committed-use discount (CUD) contract purchase is being requested

## When NOT to Use

Do not use this skill when:

- The task is a read-only cost report review with no billing mutation intent
- The task involves resource rightsizing or scheduling that does not touch billing account settings
- The task is unrelated to GCP billing, quotas, or committed-use discounts
- The task involves AWS Cost Explorer, Azure Cost Management, or other non-GCP billing systems

## Pre-Flight Checklist

Before executing any billing or quota mutation, verify all of the following:

Verify each item before acting: Billing account identity confirmed; Active principal confirmed; Current budget inventory captured; CUD commitment inventory captured; Quota usage vs. limits assessed; Financial authority confirmed; Service suspension risk assessed.

## Required Confirmation

The operator must explicitly state all of the following before any mutation is executed:

- "I confirm the billing account is `<BILLING_ACCOUNT_ID>` and the project is `<PROJECT_ID>`."
- "I have reviewed the current budget inventory and the proposed change is `<SPECIFIC_CHANGE>`."
- "I have financial authority for this change (or I confirm that `<APPROVER_NAME>` has provided written approval)."
- "I approve this billing/quota action."
- For CUD purchases: "I understand this is a `<1/3>`-year non-cancellable commitment of approximately `<$AMOUNT>` and I approve the purchase."

## Execution Steps

1. Capture pre-change billing state: budget list, CUD inventory, quota usage.
2. Confirm active principal has `roles/billing.admin` (for billing changes) or the appropriate project-level role (for quota requests).
3. Present the planned action, financial impact estimate, and current inventory to the operator for explicit approval.
4. Execute the mutation:
   - Update budget: Use Cloud Console or Billing API (no direct gcloud budget mutation CLI; use `gcloud billing budgets update` if available or Billing API).
   - Purchase CUD: Via Cloud Console > Committed Use Discounts or via `gcloud compute commitments create`.
   - Request quota increase: Via GCP Console > IAM & Admin > Quotas, or `gcloud alpha services quota update` (where available).
5. Confirm the action is reflected in the billing account or quota system.

## Rollback Procedure

Reversibility: Budget threshold change (reversible); CUD commitment purchase (NOT reversible); Quota increase (reversible). Recovery steps are in the linked reference.

## References

- [Pre-flight items, rollback, verification and response shape](references/preflight-rollback-and-response.md): load always before any live change, and when working the pre-flight items, planning recovery, verifying after a change or shaping the response.
- [Workflow and output](references/workflow-and-output.md): load for the full step-by-step workflow and expected output format.
- [Official sources](references/official-sources.md): load when grounding service behavior in primary documentation.
