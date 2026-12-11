---
name: salesforce-flow-debugger-skill
description: "Diagnoses Salesforce Flow failures from pasted error messages or (in T1 mode) live Flow Interview logs fetched via sf CLI. Identifies the failing node, root cause, and provides specific fix recommendations including fault path design, data type corrections, and null handling. TRIGGER when: user says debug this flow error, flow failed with, flow interview error, why did my flow fail, flow is not working, flow throws error, flow interview fault. Trigger phrases: flow error, interview log, fault path, flow failed on. DO NOT TRIGGER when: writing new flows from scratch (route to generating-flow skill), reviewing static Flow configuration for quality (use salesforce-flow-automation-review-skill), deploying Flows to a new environment (use salesforce-deployment-validator-skill)."
license: MIT
allowed-tools: Bash(sf data query:*) Bash(sf org list metadata:*) Read Grep Glob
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
    required: ["View Setup and Configuration", "View Setup"]
    denied: ["ModifyAllData", "ViewAllData", "ViewEncryptedData", "ModifyMetadata", "AuthorApex"]
---

# salesforce-flow-debugger-skill

Hybrid T0/T1 skill that diagnoses Salesforce Flow failures. Works in two modes:

- **T0 mode (default):** Takes a pasted Flow error message or pasted Flow
  Interview log export. No org connection needed.
- **T1 mode (optional):** Fetches the Flow definition via
  `sf org list metadata` and queries `FlowInterviewLog` records via
  `sf data query` to retrieve live failure context.

Identifies the failing node, root cause, fix recommendation, and fault path
design guidance. Outputs a structured diagnosis with an audit envelope.

## When This Skill Owns the Task
Use `salesforce-flow-debugger-skill` when the work is to **diagnose why
a Flow failed or is not working**:
- "My Flow failed with: 'This record failed to save because...'"
- "Here's the Flow Interview log — what went wrong?"
- "How do I add a fault path to prevent this error?"
- Remaining examples and the delegation table (new flows, static review, deployment, Apex logs) are in the Trigger Catalog.

## Required Context
- Gather the exact error text and flow context before diagnosing; see the Required Context reference.

## Workflow
- Parse the error, optionally fetch Flow metadata and FlowInterviewLog (T1 only), classify the root cause, recommend a specific fix, and emit the diagnosis with the audit envelope.

## Safety
- T0 mode (default): static analysis of pasted input only; no org connection and no `sf` CLI commands.
- T1 mode (optional): read-only runtime, only after the user confirms the org alias and requests a live log fetch; sandbox orgs only, maximum 10 most recent fault records, no bulk log extraction.
- Least privilege: scopes `api` and `refresh_token` only; never `ModifyAllData`, `ViewAllData`, `ViewEncryptedData`, `ModifyMetadata` or `AuthorApex`.
- Production T1 needs explicit user confirmation and production safety review; refuse DML fixes (route to `salesforce-live-guard-agent`) and refuse requests to skip redaction.
- Always redact record IDs, user IDs, org IDs, instance URLs and PII variable values; never include OAuth tokens or session IDs; log each redaction in `redaction_log`.
- Full contract, refusal triggers, redaction rules, stop conditions and security notes: [Safety Rules](references/safety-rules.md) — Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Reference File Index

| File | When to read |
|---|---|
| `references/flow-error-patterns.md` | Common Flow errors and their root causes |
| `references/fault-path-design.md` | When and how to add fault connectors |
| `references/interview-log-redaction.md` | Sanitizing FlowInterviewLog output |

- [Trigger Catalog](references/trigger-catalog.md) — Load when: deciding whether this skill owns the task or which skill to delegate to.
- [Required Context](references/required-context.md) — Load when: gathering inputs before diagnosing.
- [Workflow](references/workflow.md) — Load when: diagnosing a flow failure step by step.
- [Quality Rubric](references/quality-rubric.md) — Load when: scoring diagnosis quality before emitting results.
- [Response Contract](references/response-contract.md) — Load when: emitting the audit envelope, composing output, or handing off.
