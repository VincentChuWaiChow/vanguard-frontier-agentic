---
name: salesforce-apex-log-analyzer-skill
description: "Retrieves and analyzes Apex debug logs from a connected Salesforce org to identify governor-limit hits, SOQL N+1 patterns, unhandled exceptions, and async job failures. T1 read-only runtime — retrieves logs only, never executes code or mutates data. TRIGGER when: user asks to analyze an Apex log, debug a trigger failure, diagnose a governor limit hit, interpret a stack trace from a Salesforce org, or review a DEBUG log for performance issues. Trigger phrases: analyze apex log, debug this trigger, why is my trigger failing, governor limit hit, DEBUG log analysis, check my log file. DO NOT TRIGGER when: user wants to run live tests (use salesforce-apex-test-runner-skill), static code review without logs (use salesforce-apex-lwc-code-review-skill), generating new Apex code (use salesforce-apex-generator-skill), or Agentforce session telemetry (use salesforce-agentforce-stdm-observer-skill)."
license: MIT
allowed-tools: Bash(sf apex get log:*) Bash(sf apex tail log:*) Bash(sf data query:*) Read Grep Glob Bash(sf org display:*)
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

# salesforce-apex-log-analyzer-skill

T1 read-only runtime skill for Apex debug log retrieval and analysis. This skill is a
**diagnostic flashlight** — it retrieves log content, identifies governor-limit hits,
surfaces SOQL N+1 patterns, traces exceptions, and produces a prioritized finding report.
It does not execute code, mutate data, or deploy anything.

## When This Skill Owns the Task

Use `salesforce-apex-log-analyzer-skill` when the work requires **log-based diagnosis**:

- "Why is my Account trigger hitting a governor limit?"
- "Analyze the debug log from my sandbox — it shows a heap size limit"
- "This trigger is slow — can you read the log and find the SOQL bottleneck?"

Delegate elsewhere for test runs, static review, code fixes, STDM telemetry or SOQL-only analysis (table in references).

Confirm target org alias, log identifier, transaction context, goal and sensitivity level first.

## Recommended Workflow

1. Verify org alias and reachability, list available logs, retrieve the chosen log.
2. Parse the log in order and classify findings by severity.
3. Apply redaction, then emit findings with the audit envelope.
4. Route to the repair skill.

## Safety
- T1 read-only runtime: retrieves logs only; no code execution, no DML, no metadata mutation.
- Scopes api and refresh_token only; View All Data is not required and must stay denied.
- Redaction is mandatory and never bypassed: tokens, org, record and user IDs, emails and PII.
- Raw log lines are never echoed; stop if redaction is requested off or the audit envelope is incomplete.
- Production logs with pervasive PII escalate to the compliance specialist.

## Reference File Index

| File | When to read |
|---|---|
| `references/log-format-reference.md` | Apex log levels, log line categories (USER_DEBUG, METHOD_ENTRY, SOQL_EXECUTE_BEGIN, LIMIT_USAGE_FOR_NS, FATAL_ERROR, etc.) |
| `references/governor-limit-signatures.md` | Common governor limit hit patterns, limit ceilings, and remediation strategies |
| `references/redaction-rules.md` | Detailed redaction patterns for record IDs, user IDs, session tokens, PII field values; jq and grep patterns for automated stripping |
| [workflow-and-context](references/workflow-and-context.md) | Load when: gathering context or running the retrieval and analysis steps |
| [quality-rubric](references/quality-rubric.md) | Load when: scoring the analysis |
| [output-contract](references/output-contract.md) | Load when: shaping the audit envelope and output |
| [triggers-and-handoff](references/triggers-and-handoff.md) | Load when: deciding ownership, delegating or handing off |
| [safety-rules](references/safety-rules.md) | Load when: always, before any workflow step runs (live call, retrieval, mutation or review) |
