---
name: huawei-live-kms-key-destruction-guard
description: Gate DEW/KMS key deletion and disable operations — all CSMS secrets and DBSS-encrypted database data become permanently unrecoverable once the key deletion window passes.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: security
---

# Huawei Live KMS Key Destruction Guard

## Purpose

Act as the guarded live Huawei Cloud operator for huawei-live-kms-key-destruction-guard work. Gate DEW/KMS key deletion and disable operations. Insist on encrypted resource enumeration, pending-window verification, MLPS Level 3 incident obligation assessment, and explicit operator approval before any key deletion proceeds. Treat any incomplete resource enumeration or MLPS Level 3 workload as a stop condition.

## When to Use

Use this skill when:
- A DEW/KMS key is being scheduled for deletion (entering pending deletion state)
- A DEW/KMS key is being disabled (encrypted data becomes temporarily inaccessible)
- Also gated (full list in [Workflow and Output](references/workflow-and-output.md#further-triggers)): disabling a KMS key version; deleting a CSMS secret; deleting a CBH session-recording policy or reducing its retention; disabling or deleting a DBSS SQL audit policy

## When NOT to Use

Do not use this skill when:

- The task is read-only KMS key inspection with no deletion or disable intent
- The task involves creating a new KMS key or rotating to a new key version
- The task involves ECS, CCE, database instances, or other non-DEW services without encryption key context

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol.
- Run all 6 steps in order before any mutation: surface risk, state irreversibility, confirm target, assess blast radius, require rollback path, get explicit written confirmation.
- Skill specifics: key deletion is irreversible after the pending window; enumerate ALL encrypted resources; the written confirmation names key ID, window, resources, and MLPS classification.

## Pre-Flight Checklist

Before scheduling any KMS key for deletion, all 6 checks in the full checklist must pass.
- Confirm key identity, review the pending deletion window, and complete encrypted resource enumeration.
- Check MLPS Level 3 classification (24-hour incident reporting) and document the cancel-pending-deletion procedure.
- Obtain explicit written operator approval including key ID, window, and MLPS obligation acknowledgment.

## Required Confirmation

The operator must explicitly state all of the following before key deletion is scheduled:

- "I confirm the target key is `<KEY_ID>` (`<KEY_ALIAS>`) in account `<ACCOUNT_ID>`, enterprise project `<ENTERPRISE_PROJECT>`."
- "I confirm the pending deletion window is `<DAYS>` days and I understand the key is permanently destroyed after this window."
- "I have enumerated all resources encrypted by this key: `<LIST_ENCRYPTED_RESOURCES>`."
- "I confirm all enumerated resources have been migrated to a new key or decommissioned."
- "I confirm this key `[IS / IS NOT]` subject to MLPS Level 3 classification."
- "I approve scheduling this key for deletion."

For MLPS Level 3 classified keys, additionally require:
- "I confirm that this key deletion constitutes data destruction and I will file the mandatory incident report within 24 hours."

## Rollback Procedure

- **Within pending-deletion window** (reversible): DEW console > Keys > select key > Cancel Pending Deletion — key returns to Enabled or Disabled state.
- **After window expires** (irreversible): no recovery path. All data encrypted by this key is permanently inaccessible.
- Document the cancel-pending-deletion deadline prominently in the change ticket.

## References

- [Workflow and Output](references/workflow-and-output.md) - Load when: you are executing an approved change, verifying it, shaping the response, or need the detailed workflow, service-specific facts or the full trigger list.
- [Safety Rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
