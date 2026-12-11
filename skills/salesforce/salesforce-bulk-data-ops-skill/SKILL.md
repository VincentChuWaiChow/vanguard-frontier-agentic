---
name: salesforce-bulk-data-ops-skill
description: "Generates scripts for Salesforce bulk data operations: mass owner reassignment, record deduplication (Apex MergeOpportunities pattern), mass field update, batch close stale records, contact deactivation, and lead conversion. Outputs both Data Loader CSV transformation templates and Anonymous Apex scripts ready for sf apex run. T0 generation only — T2 dry-run execution requires salesforce-deployment-validator-skill. TRIGGER when: user says reassign owners, mass update field, deduplicate records, bulk close opportunities, mass deactivate contacts, data loader script, batch update, bulk reassign, clean up stale records. DO NOT TRIGGER when: single record updates (use salesforce-soql-explorer-skill for lookup then handoff), permanent hard-deletes (T3 prohibited, route to salesforce-live-guard-agent), schema or field changes (use salesforce-metadata-fetcher-skill)."
license: MIT
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-21"
  category: generation
  lifecycle: experimental
  execution_tier: static-review
  mcp_servers: []
  oauth_scopes: []
  run_as_permissions:
    required: []
    denied: []
---

# salesforce-bulk-data-ops-skill

Pure-generation T0 skill that produces production-safe scripts for bulk
Salesforce data operations. Outputs both:

1. **Data Loader CSV transformation templates** — ready-to-use column
   mappings and example CSV structures for the Salesforce Data Loader
2. **Anonymous Apex scripts** — safe for `sf apex run --file` in sandbox,
   with bulkification, error queues, partial success handling, and audit
   logging built in

Nothing is executed by this skill. Execution requires human review, sandbox
dry-run via `salesforce-deployment-validator-skill`, and production approval
via `salesforce-live-guard-agent`.

## When This Skill Owns the Task

Use `salesforce-bulk-data-ops-skill` when the work is to **generate the
script or template** for a bulk data operation:

- "Generate an Apex script to reassign all Opportunities from user A to user B"
- "Write a Data Loader CSV template to bulk update the Account rating field"
- "Create an Anonymous Apex script to close stale Opportunities older than 90 days"

Delegate elsewhere for single-record lookups, schema changes, sandbox dry-runs, production approval or CSV field mapping (table in references).

Confirm operation type, target object, filter criteria, volume estimate and environment first.

## Recommended Workflow
1. Classify the operation and select the right template.
2. Generate the backup strategy and the Apex script with safety patterns.
3. Add audit logging; generate a Data Loader template if requested.
4. Emit structured output with T2/T3 caveats.

## Safety
- T0 static generation only: no org connection, no CLI execution; scripts are text and are never executed here.
- Hard-deletes (emptyRecycleBin, DELETELIST) are T3 prohibited; use soft-delete only.
- Sandbox dry-run is mandatory before production; production runs need salesforce-live-guard-agent approval.
- Use allOrNone=false, no hardcoded IDs, and stop above 10,000 DML operations in one anonymous run.

## Reference File Index

| File | When to read |
|---|---|
| `references/data-loader-templates.md` | Data Loader operation templates with CSV patterns |
| `references/anonymous-apex-patterns.md` | Database.update with allOrNone=false, error collection, batching |
| `references/rollback-strategy.md` | Backup patterns, soft-delete vs. hard-delete, Field History, Recycle Bin |
| [workflow-and-context](references/workflow-and-context.md) | Load when: gathering context or generating a script step by step |
| [output-and-rubric](references/output-and-rubric.md) | Load when: scoring a script or shaping the response |
| [triggers-and-handoff](references/triggers-and-handoff.md) | Load when: deciding ownership, delegating or handing off |
| [safety-rules](references/safety-rules.md) | Load when: always before generating any script |
