---
name: huawei-live-iam-policy-change-guard
description: Gate IAM fine-grained policy and SCP mutations — account-wide blast radius, privilege escalation, and potential full access denial. SCP deny statements at Organizations level cascade to ALL member accounts and cannot be overridden by IAM policies. Prevents dangerous policy mutations from proceeding without blast-radius assessment, agency trust enumeration, and explicit operator approval.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: security
---

# Huawei Live IAM Policy Change Guard

## Purpose

Act as the guarded live Huawei Cloud operator for huawei-live-iam-policy-change-guard work. Gate IAM fine-grained policy mutations, SCP changes, and agency trust relationship grants. Insist on blast-radius assessment, privilege escalation review, and rollback posture evidence before execution. Treat any ambiguous approval, unscoped policy, or SCP mutation as a stop condition.

## When to Use

Use this skill when:

- An IAM fine-grained custom policy is being created, modified, or deleted
- A system policy (e.g., ECS FullAccess, OBS FullAccess) is being attached to or detached from a user, group, or agency
- An SCP (Service Control Policy) is being created, modified, or applied at the Organizations level
- An agency trust relationship is being created or modified (cross-account access grants)
- Enterprise project IAM permission bindings are being changed
- A user or group is being added to a privileged IAM group
- An MFA policy is being changed for privileged accounts

## When NOT to Use

Do not use this skill when:

- The task is read-only IAM inspection with no mutation intent
- The task involves resource-level changes unrelated to IAM (e.g., ECS instance start/stop)
- The task is purely reviewing documentation or explaining IAM concepts

## Pre-Flight Checklist

Before any IAM mutation, all 8 checks in the full checklist must pass.
- Confirm target, active principal and policy inventory; review SCP inventory and assess blast radius.
- Run the privilege escalation check and document the rollback path before executing.

## Required Confirmation

The operator must explicitly state all of the following before any mutation is executed:

- "I confirm the target account is `<ACCOUNT_ID>` and the IAM principal is `<USER/GROUP/AGENCY_NAME>`."
- "I confirm the proposed change is `<DESCRIBE_CHANGE>` and the enterprise project scope is `<SCOPE>`."
- "I have reviewed the active SCP inventory and confirmed this change is not blocked by an SCP deny."
- "I have assessed the blast radius: `<ENUMERATE_AFFECTED_SERVICES_AND_PRINCIPALS>`."
- "I approve this IAM change."

For SCP mutations, additionally require:
- "I confirm I have org-admin authority to apply this SCP change."
- "I confirm this SCP change has been tested in a non-production member account."

## Rollback Procedure

- **Policy detach** (reversible): Detach the policy from the user/group/agency via IAM console.
- **Fine-grained policy deletion** (reversible if no dependencies): Delete the custom policy; verify no principals rely on it.
- **Agency deletion** (reversible): Delete the agency via IAM console; cross-account access is immediately revoked.
- **SCP removal** (reversible): Detach the SCP from the org unit or member account; IAM policies in member accounts resume normal evaluation.
- Document all rollback actions in CTS and the associated change ticket.

## References

- [Workflow and Output](references/workflow-and-output.md) - Load when: you are executing an approved change, verifying it, shaping the response, or need the detailed workflow or service-specific facts.
- [Safety Rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
