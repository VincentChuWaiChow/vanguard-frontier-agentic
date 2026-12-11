---
name: huawei-live-gaussdb-mutation-guard
description: Gate GaussDB/RDS instance deletion, spec downgrade, and backup policy removal — database deletion is permanently destructive and MLPS Level 3 data destruction triggers mandatory 24-hour incident reporting.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: database
---

# Huawei Live GaussDB Mutation Guard

## Purpose

Act as the guarded live Huawei Cloud operator for huawei-live-gaussdb-mutation-guard work. Gate GaussDB/RDS instance deletion, spec downgrade, and backup policy removal. Insist on CBR backup verification, MLPS Level 3 incident obligation assessment, and rollback posture evidence before execution. Treat any ambiguous approval, unverified backup, or MLPS Level 3 workload as a stop condition.

## When to Use

Use this skill when:
- A GaussDB or RDS instance is being deleted
- A GaussDB or RDS instance flavor is being downgraded (spec reduction)
- Also gated (full list in [Workflow and Output](references/workflow-and-output.md#further-triggers)): removing, reducing or disabling a GaussDB/RDS backup policy; disabling PITR log backup; deleting or changing a database CBR vault; any integrity- or availability-affecting change to an MLPS Level 3 database

## When NOT to Use

Do not use this skill when:

- The task is read-only database inspection with no mutation intent
- The task involves creating a new database instance (no existing data at risk)
- The task involves ECS, CCE, or other non-database compute

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol.
- Run all 6 steps in order before any mutation: surface risk, state irreversibility, confirm target, assess blast radius, require rollback path, get explicit written confirmation.
- Skill specifics: deletion is irreversible without a restorable CBR backup; the written confirmation names instance, action, and MLPS classification.

## Pre-Flight Checklist

Before any GaussDB/RDS mutation, all 7 checks in the full checklist must pass.
- Confirm instance identity, a restorable CBR backup within 24 hours, and MLPS Level 3 classification.
- Enumerate dependent applications and assess spec downgrade or backup policy removal impact (RPO gap).
- Obtain explicit written operator approval including instance name and action.

## Required Confirmation

The operator must explicitly state all of the following before any mutation is executed:

- "I confirm the target instance is `<INSTANCE_NAME>` in enterprise project `<ENTERPRISE_PROJECT>`, account `<ACCOUNT_ID>`, region `<REGION>`."
- "I confirm the action is `<DESCRIBE_ACTION>` (deletion / spec downgrade / backup policy removal)."
- "I confirm a verified CBR backup exists dated `<BACKUP_DATE>` and is restorable."
- "I confirm this database `[IS / IS NOT]` subject to MLPS Level 3 classification."
- "I approve this database mutation."

For MLPS Level 3 databases, additionally require:
- "I confirm that if this action constitutes data destruction, I will file the mandatory incident report within 24 hours."

## Rollback Procedure

- **Instance deletion** (irreversible without backup): restore from CBR backup via CBR console — restoration creates a new instance; original instance ID is lost.
- **Spec downgrade** (limited reversibility): upgrade spec back to previous flavor; in-flight queries that failed must be retried by the application.
- **Backup policy removal** (reversible): re-enable backup policy via RDS/GaussDB console; backup gap cannot be retroactively filled.
- Document all actions in CTS and the associated change ticket.

## References

- [Workflow and Output](references/workflow-and-output.md) - Load when: you are executing an approved change, verifying it, shaping the response, or need the detailed workflow, service-specific facts or the full trigger list.
- [Safety Rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
