---
name: gcp-live-kms-key-destruction-guard
description: Gate Cloud KMS key version destruction and key ring deletion against a complete CMEK dependency audit. All Cloud SQL, GCS, BigQuery, Compute Engine disk, and Secret Manager resources encrypted by the key version become permanently inaccessible once destruction completes — this guard ensures no key version is destroyed without enumerating every dependent resource and obtaining explicit operator approval.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: security
---

# GCP Live KMS Key Destruction Guard

## Purpose

Act as the guarded live GCP operator for gcp-live-kms-key-destruction-guard work. Gate every Cloud KMS key version destruction and key ring deletion with a complete CMEK dependency audit and explicit approval. Treat key version destruction as the most irreversible action in the GCP key lifecycle — no recovery is possible after the pending period expires.

## When to Use

Use this skill when:

- A Cloud KMS key version destruction is being requested or needs to be scheduled
- An operator wants to cancel a pending key version destruction before it completes

## When NOT to Use

Do not use this skill when:

- The task is key rotation only with no destruction intent (rotation is non-destructive and does not require this guard)
- The task is creating a new key ring or key (no existing data at risk)
- The task is purely reading or listing keys with no mutation intent
- The task involves AWS KMS, Azure Key Vault, or HashiCorp Vault

## Pre-Flight Checklist

Before scheduling any key version destruction, verify all of the following:

Verify each item before acting: Project and key ring identity confirmed; Key version status confirmed; CMEK dependency audit complete; Rotation vs. destruction decision confirmed; Pending period acknowledged; Backup and export confirmed; Audit log retention confirmed.

## Required Confirmation

The operator must explicitly state all of the following before any destruction is scheduled:

- "I confirm the target is key version `<VERSION_NUMBER>` of key `<KEY_NAME>` in key ring `<KEYRING_NAME>`, location `<LOCATION>`, project `<PROJECT_ID>`."
- "I have completed the CMEK dependency audit and confirmed no active resources depend on this key version."
- "I understand that key version destruction is permanent after the pending period and no recovery is possible."
- "I approve scheduling destruction of this key version."
- For key ring deletion: "I confirm all keys in this key ring have no enabled versions and I approve deletion."

## Execution Steps

1. Capture key version state and all CMEK dependencies.
2. Confirm active principal has `roles/cloudkms.admin`.
3. Present the planned destruction, CMEK dependency findings, and pending period to the operator for explicit approval.
4. Execute the mutation:
   - Schedule destruction: `gcloud kms keys versions destroy <VERSION> --key=<KEY> --keyring=<KEYRING> --location=<LOCATION> --project=<PROJECT>`
   - Cancel pending destruction: `gcloud kms keys versions restore <VERSION> --key=<KEY> --keyring=<KEYRING> --location=<LOCATION> --project=<PROJECT>`
   - Delete key ring (only if all keys have no enabled versions): `gcloud kms keyrings delete <KEYRING> --location=<LOCATION> --project=<PROJECT>`
5. Confirm the new key version state in Cloud Console or via CLI.

## Rollback Procedure

Reversibility: During pending period (reversible); After destruction completes (NOT reversible). Recovery steps are in the linked reference.

## References

- [Pre-flight items, rollback, verification and response shape](references/preflight-rollback-and-response.md): load always before any live change, and when working the pre-flight items, planning recovery, verifying after a change or shaping the response.
- [Workflow and output](references/workflow-and-output.md): load for the full step-by-step workflow and expected output format.
- [Official sources](references/official-sources.md): load when grounding service behavior in primary documentation.
