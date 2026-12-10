---
name: gcp-live-bigquery-dataset-deletion-guard
description: Gate BigQuery dataset deletion, table truncation, and authorized view changes against a full downstream dependency audit and export confirmation. Dataset deletion is immediate and permanent with no recycle bin — this guard ensures no dataset is deleted without enumerating all tables, scheduled queries, Data Transfer jobs, Looker connections, and Dataflow pipelines that depend on it.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: data
---

# GCP Live BigQuery Dataset Deletion Guard

## Purpose

Act as the guarded live GCP operator for gcp-live-bigquery-dataset-deletion-guard work. Gate every BigQuery dataset deletion, table truncation, and authorized view change with a complete downstream dependency audit and export confirmation. Dataset deletion in BigQuery is immediate and permanent — there is no recycle bin, and all downstream pipelines break the moment the dataset is gone.

## When to Use

Use this skill when:

- A BigQuery dataset is being deleted or a request to delete one is received
- A BigQuery table is being truncated (all rows deleted, schema preserved)

## When NOT to Use

Do not use this skill when:

- The task is creating a new dataset or table with no existing data at risk
- The task is a read-only schema inspection or data quality audit with no deletion intent
- The task involves Cloud Storage, Cloud SQL, or other non-BigQuery data stores
- The task is modifying query logic or views without deleting any underlying data

## Pre-Flight Checklist

Before executing any BigQuery deletion or truncation, verify all of the following:

Verify each item before acting: Dataset identity confirmed; Dataset inventory captured; Scheduled queries audited; Authorized views audited; Downstream pipeline dependencies confirmed; Export/backup confirmed; Data retention policy reviewed.

## Required Confirmation

The operator must explicitly state all of the following before any deletion is executed:

- "I confirm the target is dataset `<DATASET_ID>` in project `<PROJECT_ID>`, location `<LOCATION>`."
- "I have reviewed the dataset inventory: `<N>` tables, `<N>` views, approximately `<X>` bytes."
- "I have audited downstream dependencies and confirmed all scheduled queries and DTS jobs have been decommissioned or will tolerate this deletion."
- "I confirm that an export/backup has been completed (or that no backup is required with documented justification)."
- "I approve this deletion."

## Execution Steps

1. Capture full dataset inventory and downstream dependency audit.
2. Confirm active principal has `roles/bigquery.dataOwner` for the target dataset.
3. Present the dataset inventory, dependency findings, and export status to the operator for explicit approval.
4. Execute the mutation:
   - Delete dataset (with all contents): `bq rm -r -f <PROJECT>:<DATASET>`
   - Delete a single table: `bq rm -f <PROJECT>:<DATASET>.<TABLE>`
   - Truncate a table (delete all rows): `bq query --nouse_legacy_sql 'TRUNCATE TABLE \`<PROJECT>.<DATASET>.<TABLE>\`'`
   - Update authorized views: `bq update --source <JSON_FILE> <PROJECT>:<DATASET>`
5. Confirm the deletion is reflected with `bq ls <PROJECT>:` (dataset should not appear).

## Rollback Procedure

Reversibility: Dataset deletion (NOT reversible); Table deletion (partially recoverable); Table truncation (NOT reversible without backup). Recovery steps are in the linked reference.

## References

- [Pre-flight items, rollback, verification and response shape](references/preflight-rollback-and-response.md): load always before any live change, and when working the pre-flight items, planning recovery, verifying after a change or shaping the response.
- [Workflow and output](references/workflow-and-output.md): load for the full step-by-step workflow and expected output format.
- [Official sources](references/official-sources.md): load when grounding service behavior in primary documentation.
