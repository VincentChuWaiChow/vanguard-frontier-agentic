---
name: salesforce-metadata-fetcher-skill
description: "Fetches Salesforce metadata (objects, fields, flows, validation rules, permission sets, profiles, Apex classes/triggers, Lightning components) live from a connected org under T1 least-privilege scope (api + refresh_token only, no ModifyMetadata grant — uses sf org list metadata and REST describe endpoints requiring only View Setup and Configuration). Sanitizes output (redacts org IDs, user IDs, hardcoded values) and feeds downstream review skills: salesforce-metadata-review-skill, salesforce-flow-automation-review-skill, salesforce-permission-model-review-skill, salesforce-apex-lwc-code-review-skill. TRIGGER when: user asks to fetch metadata live, retrieve object schema, list flows, list permission sets, retrieve Apex classes, fetch validation rules, or wants live org schema rather than pasting XML. Trigger phrases: fetch metadata, retrieve from org, show me the schema, list my flows, get object describe, pull validation rules from prod. DO NOT TRIGGER when: only data records are needed (use salesforce-soql-explorer-skill); user has already pasted metadata XML (use salesforce-metadata-review-skill directly); request requires deploying metadata (T2/T3 — use salesforce-deployment-validator-skill)."
license: MIT
allowed-tools: Bash(sf org list metadata:*) Bash(sf project retrieve:*) Bash(sf sobject describe:*) Bash(sf org display:*) Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: 0.1.0
  updated: 2026-05-21
  category: operational
  lifecycle: experimental
  execution_tier: read-only-runtime
  mcp_servers: []
  oauth_scopes: ["api", "refresh_token"]
  run_as_permissions:
    required: ["View Setup and Configuration"]
    denied: ["ModifyAllData", "ViewAllData", "ViewEncryptedData", "ModifyMetadata", "AuthorApex", "ManageConnectedApps", "Customize Application"]
---

# salesforce-metadata-fetcher-skill

Fetches Salesforce metadata live from a connected org under T1 least-privilege scope,
sanitizes output, and routes sanitized payloads to the appropriate downstream review skill.
This skill **eliminates the hand-paste requirement** across the entire Vanguard Salesforce
review portfolio — admins no longer need to manually export XML and paste it into review skills.


## When This Skill Owns the Task

This skill owns the task when the user wants **live metadata from a connected org** rather
than supplying a pre-exported file.

### Explicit ownership signals

- "Fetch the Account object schema from my org"
- "List all flows in production"
- "Show me the PermissionSet called Sales_Rep"

Delegate everything else (SOQL records, pasted XML review, deploys, org assessment, permission topology) per the routing table in the trigger catalog.

## Recommended Workflow

1. Verify org connectivity (`sf org display`); stop if not connected.
2. Confirm the metadata type is in the allowed T1 list; elevated types need explicit confirmation.
3. List before retrieving; prefer REST describe over `sf project retrieve start`.
4. Sanitize all output, emit the audit envelope, then hand off to the downstream review skill.
5. Apply the stop conditions at every step.

## Safety and Security Boundaries

- Read-only at runtime: never write to the org, deploy metadata, or execute Apex.
- T1 least privilege only: scopes `api` + `refresh_token`; never `ModifyMetadata`, `AuthorApex` or `ManageConnectedApps`.
- Never repeat org IDs or user IDs verbatim; use placeholders.
- Never pass unsanitized output downstream; reject payloads with URL credentials or Named Credential headers.
- Refuse before execution: wildcard "dump everything" retrieval; encryption-configuration types
  (`EncryptionKey`, `TenantSecret`, `ManagedContentType`); a regulated-vertical production org
  without confirmed compliance review coverage; full Profile or PermissionSet retrieval from a
  production-named alias without explicit confirmation.
- Stop mid-execution on encrypted-field markers, suspected secrets, hardcoded session IDs,
  incomplete sanitization, or a regulated-vertical production org with no compliance review skill declared.

## References

- [Trigger catalog and delegation routing](references/trigger-catalog.md) - Load when: deciding whether this skill owns a request.
- [Workflow detail](references/workflow.md) - Load when: running any retrieval step.
- [Response contract](references/response-contract.md) - Load when: producing output, audit envelope or handoff.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Sanitization rules](references/sanitization-rules.md) - Load when: redacting output.
- [Delegation routing](references/delegation-routing.md) and [CLI commands](references/cli-commands.md) - Load when: choosing the downstream skill or command.

