---
name: salesforce-soql-generator-skill
description: "Generates SOQL queries from natural-language requirements without executing them. T0 generation skill — emits ready-to-paste SOQL with selectivity analysis, governor-limit guidance, and a 100-point quality score. Pairs with salesforce-soql-explorer-skill for live execution. TRIGGER when: user describes a query in plain English, asks for SOQL syntax help, needs an aggregate or relationship query, wants a pipeline hygiene query, needs report-equivalent SOQL. Trigger phrases: \"write SOQL for\", \"how do I query\", \"give me a SOQL query\", \"find all opportunities where\", \"count contacts with\", \"pipeline by stage SOQL\", \"stale leads query\". DO NOT TRIGGER when: the query needs to be executed live (use salesforce-soql-explorer-skill); when DML is required (T3 — escalate); when the user wants permission-set diagnostic SOQL (specialized form — use salesforce-permission-model-review-skill)."
license: MIT
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: 0.1.0
  updated: 2026-05-21
  category: generation
  lifecycle: experimental
  execution_tier: static-review
  mcp_servers: []
  oauth_scopes: []
  run_as_permissions:
---

# salesforce-soql-generator-skill

Pure generation skill — plain English to production-ready SOQL. This skill
is a **translator**, not an executor. It produces ready-to-paste queries with
selectivity analysis and governor-limit guidance, then hands off to
`salesforce-soql-explorer-skill` for live execution.

## When This Skill Owns the Task

Use `salesforce-soql-generator-skill` when the work requires **query authoring**
from a description, not live data retrieval:

- "Write SOQL to find all opportunities closing this quarter with no next step"
- "Give me a query to count contacts by account with no email"
- "How do I query stale leads not modified in 90 days?"
- "I need aggregate SOQL for pipeline by stage and owner"
- "Generate the SOQL equivalent of this report"


Delegate live execution, permission diagnostics, DML-driving queries and Apex selectors per the routing table in the trigger catalog.

## Recommended Workflow

1. Confirm the target sObject, purpose and the other required context; state assumptions.
2. Generate the simplest correct query (enumerated fields, selective WHERE, appropriate LIMIT).
3. Score selectivity and add governor-limit guidance.
4. Provide variants, then emit ready-to-paste SOQL with a handoff recommendation.

## Safety Boundaries

- Generation only: this skill is a translator, not an executor; it never runs queries against a live org.
- Hand off to `salesforce-soql-explorer-skill` for live execution.
- Review with `salesforce-metadata-review-skill` first when query results will drive DML or automation.

## Reference File Index


| File | When to read |
|---|---|
| `references/soql-syntax-quickref.md` | Syntax reference for SELECT, WHERE, GROUP BY, HAVING, ORDER BY, LIMIT, FOR clauses |
| `references/common-patterns.md` | Pre-built patterns for pipeline, stale records, ownership audit, junction objects |
| `references/governor-limits.md` | Row limits, query count limits, LDV considerations, index guidance |
| [Trigger catalog](references/trigger-catalog.md) | Delegation routing for requests this skill should not own |
| [Workflow detail](references/workflow.md) | Required context and the full step procedure |
| [Response contract](references/response-contract.md) | Scoring rubric, output format, handoff rules |
| [Common pitfalls](references/common-pitfalls.md) | Checking a query before emitting it |
