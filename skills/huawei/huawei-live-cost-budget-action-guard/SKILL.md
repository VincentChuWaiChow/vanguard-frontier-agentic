---
name: huawei-live-cost-budget-action-guard
description: Gate Huawei Cloud CBC budget threshold changes, Reserved Instance purchases, and CUD commitments — budget threshold reduction can trigger service suspension and RI/CUD are non-refundable committed spend.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: finops
---

# Huawei Live Cost Budget Action Guard

## Purpose

Act as the guarded live Huawei Cloud operator for huawei-live-cost-budget-action-guard work. Gate CBC budget threshold changes, Reserved Instance purchases, and CUD commitments. Insist on spend analysis, irreversibility acknowledgment, and blast-radius assessment before execution. Treat any ambiguous approval, unreviewed commitment, or budget threshold reduction as a stop condition.

## When to Use

Use this skill when:

- A CBC budget threshold is being reduced (may trigger service suspension if threshold falls below current spend)
- A CBC budget threshold is being created or increased (governs future suspension risk)
- A Reserved Instance (RI) is being purchased (committed spend, non-refundable)
- A CUD (Committed Use Discount) is being activated (hourly commitment × term, non-refundable)
- A Cost Center tag policy is being changed in a way that affects cost attribution or budget scope
- An enterprise project cost transfer is being executed that may shift spend between budget-governed projects

## When NOT to Use

Do not use this skill when:

- The task is read-only CBC cost analysis with no purchase or threshold-change intent
- The task involves resource-level changes unrelated to billing (e.g., ECS instance start/stop)
- The task is purely reviewing cost reports or explaining RI/CUD concepts with no purchase decision

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol.
- Run all 6 steps in order before any mutation: surface risk, state irreversibility, confirm target, assess blast radius, require rollback path, get explicit written confirmation.
- Skill specifics: RI/CUD purchases are non-refundable; budget threshold reduction takes effect immediately; the written confirmation names action, account, amount, and term.

## Pre-Flight Checklist

Before any budget or commitment action, all 6 checks in the full checklist must pass.
- Confirm CBC account and enterprise project, capture current spend, and verify the new threshold is above current spend.
- Review RI/CUD utilization analysis and verify the SMN alert topic is bound.
- Obtain explicit written operator approval including account, amount, and term.

## Required Confirmation

The operator must explicitly state all of the following before any budget or commitment action is executed:

- "I confirm the CBC account is `<ACCOUNT_ID>` and the enterprise project is `<ENTERPRISE_PROJECT>`."
- "I confirm the action is `<DESCRIBE_ACTION>` (threshold change / RI purchase / CUD activation)."
- "I confirm the amount/threshold is `<VALUE>` and I understand this is `[reversible / non-refundable]`."
- "I have reviewed current spend and confirm this change will not trigger immediate service suspension."
- "I approve this action."

## Rollback Procedure

- **Budget threshold reduction** (limited reversibility): increase the threshold back to the previous level via CBC console — if suspension already triggered, service restoration may require support intervention.
- **RI/CUD purchase** (non-refundable): no refund path; manage by adjusting resource usage to maximize utilization within the commitment.
- Document all actions in CBC audit log and the associated change record.

## References

- [Workflow and Output](references/workflow-and-output.md) - Load when: you are executing an approved change, verifying it, shaping the response, or need the detailed workflow or service-specific facts.
- [Safety Rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
