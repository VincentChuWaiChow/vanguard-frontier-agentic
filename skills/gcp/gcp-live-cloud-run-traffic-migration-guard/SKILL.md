---
name: gcp-live-cloud-run-traffic-migration-guard
description: Gate Cloud Run traffic percentage migrations, min-instances changes, and revision deletions against revision health verification and rollback posture assessment. Migrating 100% traffic to a broken revision causes complete service unavailability with no automatic rollback — this guard enforces health checks, gradual canary splits, and explicit approval before any production traffic change is executed.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: delivery
---

# GCP Live Cloud Run Traffic Migration Guard

## Purpose

Act as the guarded live GCP operator for gcp-live-cloud-run-traffic-migration-guard work. Gate every Cloud Run traffic migration, min-instances change, and revision deletion with revision health verification and a documented rollback plan. Cloud Run has no automatic rollback — every traffic migration must be treated as a production outage risk until the target revision is verified healthy.

## When to Use

Use this skill when:

- A Cloud Run traffic percentage is being migrated to a new revision (canary, gradual, or full cut-over)
- A revision is being deleted and the rollback implications need to be assessed

## When NOT to Use

Do not use this skill when:

- The target is a development or staging Cloud Run service with no production traffic
- The task is deploying a new revision without changing traffic allocation (safe — new revisions default to 0% traffic)
- The task is read-only service inspection with no mutation intent
- The task involves GKE, App Engine, or other non-Cloud Run compute

## Pre-Flight Checklist

Before executing any Cloud Run traffic mutation, verify all of the following:

Verify each item before acting: Service identity confirmed; Revision inventory captured; Target revision health assessed; Current traffic split documented; Min-instances impact assessed; Revision deletion safety confirmed; Canary strategy agreed.

## Required Confirmation

The operator must explicitly state all of the following before any traffic mutation is executed:

- "I confirm the service is `<SERVICE_NAME>` in project `<PROJECT_ID>`, region `<REGION>`."
- "I confirm the target revision is `<REVISION_NAME>` and it has passed health checks."
- "I understand there is no automatic rollback — if the migration fails, I must manually re-split traffic."
- "I approve this traffic migration to `<X>%` for revision `<REVISION_NAME>`."
- For revision deletion: "I confirm revision `<REVISION_NAME>` holds no traffic and is not needed for rollback, and I approve its deletion."

## Execution Steps

1. Capture current traffic split and revision health metrics.
2. Confirm active principal has `roles/run.developer` for the target service.
3. Present the planned migration, revision health findings, and rollback target to the operator for explicit approval.
4. Execute the mutation:
   - Gradual migration (recommended): `gcloud run services update-traffic <SERVICE> --region=<REGION> --to-revisions=<REVISION>=<PERCENT> --project=<PROJECT>`
   - Full cut-over to latest: `gcloud run services update-traffic <SERVICE> --region=<REGION> --to-latest --project=<PROJECT>`
   - Update min-instances: `gcloud run services update <SERVICE> --region=<REGION> --min-instances=<N> --project=<PROJECT>`
   - Delete revision: `gcloud run revisions delete <REVISION> --region=<REGION> --project=<PROJECT>`
5. Monitor the service for errors and latency in the 5-15 minutes following the traffic change.

## Rollback Procedure

Reversibility: Traffic migration rollback (always possible while the prior revision still exists). Recovery steps are in the linked reference.

## References

- [Pre-flight items, rollback, verification and response shape](references/preflight-rollback-and-response.md): load always before any live change, and when working the pre-flight items, planning recovery, verifying after a change or shaping the response.
- [Workflow and output](references/workflow-and-output.md): load for the full step-by-step workflow and expected output format.
- [Official sources](references/official-sources.md): load when grounding service behavior in primary documentation.
