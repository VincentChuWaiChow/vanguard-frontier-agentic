---
name: salesforce-field-mapping-skill
description: "Maps CSV or spreadsheet column headers to Salesforce field API names with type mismatch detection, missing-field flagging, picklist value normalization, and API name collision detection. Used during data migration from HubSpot, Pipedrive, Excel exports, and legacy CRMs. TRIGGER when: user says map these columns to salesforce fields, field mapping for migration, convert csv headers to api names, import field mapping, migrate data from hubspot/pipedrive/excel, column mapping for data loader. DO NOT TRIGGER when: live data migration execution (use salesforce-bulk-data-ops-skill), schema design or new field creation (use salesforce-data-architecture-agent), field-level security review (use salesforce-permission-model-review-skill)."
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

# salesforce-field-mapping-skill

Pure-generation T0 skill that maps CSV/spreadsheet column headers to
Salesforce field API names with type mismatch detection. The daily-driver
for admins migrating from HubSpot, Pipedrive, Excel exports, and legacy CRMs.
Outputs a complete mapping table, type mismatch report, missing-field list,
and a Data Loader–ready column header row.

## When This Skill Owns the Task
Use `salesforce-field-mapping-skill` when the work is to **design or
validate a field mapping** for a data import:
- "I'm migrating from HubSpot — map these column headers to Salesforce Contact fields"
- "Here's my Excel export. What are the Salesforce API names?"
- "Flag any type mismatches in my column list before I import"
- Remaining examples and the delegation table (bulk data ops, data architecture, permission review, metadata fetcher) are in the Trigger Catalog.

## Required Context
- Confirm target object, source system, column header list, custom fields, operation type, external ID and multi-value fields; ask if the column header list is missing.

## Workflow
- Normalize headers, derive and match API names, detect type mismatches, flag missing fields, normalize picklists, check special-character collisions, then emit structured output.

## Safety
- Static-review (T0) only: no Salesforce org connection, no CLI commands, no live field metadata, no MCP calls.
- Never request or emit credentials, OAuth tokens, session IDs, production org IDs or user IDs; do not echo sample record values (PII); process headers only.
- Refuse and route live migration to `salesforce-bulk-data-ops-skill`; hard-deletes are T3 prohibited (route to `salesforce-live-guard-agent`).
- Stop if required fields are entirely missing, every column maps to one field, or the object or column list is not provided after clarification.
- Flag that upsert external ID fields need "External ID" checked in Setup.
- Full contract, refusal triggers, redaction rules, stop conditions and security notes: [Safety Rules](references/safety-rules.md) — Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Reference File Index

| File | When to read |
|---|---|
| `references/api-name-normalization.md` | How to derive API name from label, reserved words, length limits, collision rules |
| `references/type-mismatch-detection.md` | Common type mismatches, normalization strategies, transform patterns |
| `references/picklist-value-mapping.md` | Picklist value conversion, case sensitivity, multi-select handling |

- [Trigger Catalog](references/trigger-catalog.md) — Load when: deciding whether this skill owns the task or which skill to delegate to.
- [Required Context](references/required-context.md) — Load when: gathering inputs before mapping.
- [Workflow](references/workflow.md) — Load when: producing the mapping step by step.
- [Quality Rubric](references/quality-rubric.md) — Load when: scoring mapping quality before emitting results.
- [Response Contract](references/response-contract.md) — Load when: composing the output or handing off.
