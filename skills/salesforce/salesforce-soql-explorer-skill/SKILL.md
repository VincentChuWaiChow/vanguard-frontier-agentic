---
name: salesforce-soql-explorer-skill
description: "Executes read-only SOQL queries against a connected Salesforce org via the sf data query CLI under T1 least-privilege scope (api + refresh_token only, Run As service account with no ModifyAllData/ViewAllData/ViewEncryptedData). Returns sanitized JSON with a structured audit envelope. Live operational counterpart to the static-review skills. TRIGGER when: user asks to query records, run SOQL, fetch live data, inspect records by ID, count records, run aggregate queries, or check field values in a live org. Trigger phrases: query my org, run SOQL, show me records where, how many opportunities, what is the value of field X on record Y. DO NOT TRIGGER when: user pastes a metadata XML export for static review (use salesforce-metadata-review-skill); request requires DML — write, update, delete — those are T3 prohibited; bulk data operations needed (use salesforce-bulk-data-ops-skill); only schema metadata needed without data (use salesforce-metadata-fetcher-skill)."
license: MIT
allowed-tools: Bash(sf data query:*) Bash(sf org list:*) Bash(sf org display:*) Read Grep Glob Bash(sf sobject describe:*) Bash(jq:*)
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-21"
  category: operational
  lifecycle: experimental
  execution_tier: read-only-runtime
  mcp_servers: []
  oauth_scopes: ["api", "refresh_token"]
  run_as_permissions:
    required: ["View Setup and Configuration"]
    denied: ["ModifyAllData", "ViewAllData", "ViewEncryptedData", "ModifyMetadata", "AuthorApex", "ManageConnectedApps"]
---

# salesforce-soql-explorer-skill

Read-only live SOQL execution against a connected Salesforce org under T1
least-privilege scope. This skill is a **flashlight**, not a filing cabinet.
It queries evidence; it does not write, deploy, or mutate anything.

## When This Skill Owns the Task

Use `salesforce-soql-explorer-skill` when the work requires **live record evidence**
from a connected org:

- "Show me the Opportunity pipeline for Q3 in sandbox"
- "How many Contacts have no email address?"
- "What is the value of Account.BillingCountry for record 001Xx000001ABC?"

Delegate metadata review, schema, DML, bulk exports and change proposals per the routing table in the trigger catalog.

## Recommended Workflow

1. Confirm org alias and reachability; check the sObject and FLS.
2. Generate the simplest correct query; preview with LIMIT 5 first.
3. Execute with an appropriate LIMIT (interactive maximum 2,000).
4. Sanitize output, emit the audit envelope, hand off to a review skill if findings warrant.

## Safety and Security Boundaries

- T1 read-only: never construct or execute INSERT, UPDATE, DELETE, MERGE or UPSERT; route DML to human approval.
- Never emit OAuth tokens, refresh tokens, session IDs or real org, user and record IDs; never skip redaction.
- Skip encrypted fields (Shield PE / PMLE) entirely; mask PII unless explicitly acknowledged.
- Refuse unlisted production orgs, an unpopulatable audit envelope, and regulated-vertical orgs with unknown jurisdiction.
- Over 2,000 records: stop and route to bulk ops.

## Reference File Index


| File | When to read |
|---|---|
| `references/cli-commands.md` | sf CLI query commands, output formats, jq patterns, org introspection |
| `references/least-privilege-scope.md` | Connected App config, Run As profile design, denied permissions, token rotation |
| `references/safe-query-patterns.md` | Safe SOQL patterns, indexing rules, anti-patterns, annotated examples |
| [Trigger catalog](references/trigger-catalog.md) | Delegation routing and full ownership examples |
| [Workflow detail](references/workflow.md) | Running any query step |
| [Response contract](references/response-contract.md) | Scoring, audit envelope, output format, handoff |
| [Safety rules](references/safety-rules.md) | Load always, before any workflow step runs (live call, retrieval, mutation or review) |
