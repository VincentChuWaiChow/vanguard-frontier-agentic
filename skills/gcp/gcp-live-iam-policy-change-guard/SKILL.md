---
name: gcp-live-iam-policy-change-guard
description: Gate IAM binding mutations, org policy changes, and Service Account key creation against the GCP resource hierarchy. IAM bindings at org level propagate to all folders and projects — this guard enforces blast-radius assessment, audit-trail confirmation, and explicit authority approval before any policy mutation is executed.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: security
---

# GCP Live IAM Policy Change Guard

## Purpose

Act as the guarded live GCP operator for gcp-live-iam-policy-change-guard work. Gate every IAM binding mutation, org policy change, and Service Account key creation with explicit blast-radius assessment and authority approval. Treat org-level changes as the highest-risk category — they propagate to every resource in the hierarchy.

## When to Use

Use this skill when:

- An IAM binding must be added, modified, or removed at org, folder, or project level
- An Organization Policy constraint is being enabled, disabled, or overridden

## When NOT to Use

Do not use this skill when:

- The task is a read-only IAM audit with no mutation intent (use `roles/iam.securityReviewer` alone)
- The task involves Kubernetes RBAC within GKE only (no GCP IAM changes)
- The task is creating a new GCP project with default IAM (no pre-existing bindings at risk)
- The task is unrelated to GCP identity and access management

## Pre-Flight Checklist

Before executing any IAM mutation, verify all of the following:

Verify each item before acting: Resource hierarchy level confirmed; Active principal confirmed; Current IAM policy captured; Blast-radius assessed; Change justification documented; Service Account key inventory; Rollback plan documented.

## Required Confirmation

The operator must explicitly state all of the following before any mutation is executed:

- "I confirm the target resource is `<ORG_ID / FOLDER_ID / PROJECT_ID>` at the `<org/folder/project>` level."
- "I confirm the principal is `<PRINCIPAL_EMAIL>` and the role change is `<ADD/REMOVE> <ROLE>`."
- "I understand that org-level bindings propagate to all child resources and I have authority to make this change."
- "I approve this IAM change."
- For Service Account key creation: "I acknowledge this creates a long-lived credential and confirm Workload Identity is not available for this use case."

## Execution Steps

1. Capture pre-change IAM policy snapshot.
2. Confirm active principal has `roles/resourcemanager.organizationAdmin` (for org changes) or `roles/resourcemanager.projectIamAdmin` (for project changes).
3. Present the planned change, blast-radius assessment, and key inventory to the operator for explicit approval.
4. Execute the mutation:
   - Add binding: `gcloud [projects|resource-manager folders|organizations] add-iam-policy-binding <TARGET> --member=<MEMBER> --role=<ROLE>`
   - Remove binding: `gcloud [projects|resource-manager folders|organizations] remove-iam-policy-binding <TARGET> --member=<MEMBER> --role=<ROLE>`
   - Create SA key: `gcloud iam service-accounts keys create <KEY_FILE> --iam-account=<SA>`
   - Set org policy: `gcloud resource-manager org-policies set-policy <POLICY_FILE> --organization=<ORG_ID>`
5. Capture post-change policy snapshot and diff against pre-change snapshot.

## Rollback Procedure

Reversibility: Binding addition (reversible); Binding removal (reversible but risky); Service Account key creation (NOT reversible on creation — revoke is the mitigation); Org policy change (reversible). Recovery steps are in the linked reference.

## References

- [Pre-flight items, rollback, verification and response shape](references/preflight-rollback-and-response.md): load always before any live change, and when working the pre-flight items, planning recovery, verifying after a change or shaping the response.
- [Workflow and output](references/workflow-and-output.md): load for the full step-by-step workflow and expected output format.
- [Official sources](references/official-sources.md): load when grounding service behavior in primary documentation.
