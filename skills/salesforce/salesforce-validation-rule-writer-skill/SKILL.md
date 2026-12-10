---
name: salesforce-validation-rule-writer-skill
description: "Converts business rules described in plain English into deployable Salesforce validation rule formula syntax, including error message copy, profile bypass logic, null handling, and formula compilation safety. TRIGGER when: user says write a validation rule, create validation rule formula, block user from saving if, require field when, prevent save when, enforce that field must be filled. Trigger phrases: validation rule for, formula to block, required field logic, save condition. DO NOT TRIGGER when: reviewing existing validation rules for quality (use salesforce-platform-admin-review-agent), deploying validation rules (use salesforce-deployment-validator-skill), bulk updating multiple rules across objects (use salesforce-bulk-data-ops-skill)."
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

# salesforce-validation-rule-writer-skill

Pure-generation T0 skill that translates plain-English business rules into
production-ready Salesforce validation rule formula syntax. Outputs the
formula, a clear error message, profile bypass guidance, null handling,
and a formula compilation checklist. Nothing is deployed — this skill
generates text only.

## When This Skill Owns the Task

Use `salesforce-validation-rule-writer-skill` when the request is to **write
or design** a validation rule formula:


- "Write a validation rule that requires Billing Country when the account type is Partner"
- "Block reps from saving an Opportunity with Stage = Closed Won if Amount is blank"
- "Create a formula to enforce that Close Date cannot be in the past on new records"

Delegate review, deployment, bulk enable/disable and existing-rule lookups per the routing table in the trigger catalog.

## Recommended Workflow

1. Confirm the required context, then restate the business rule and get confirmation.
2. Decompose into atomic conditions and compose the formula with AND/OR/NOT.
3. Add the profile bypass and null handling; write the error message.
4. Run the compile safety check, then emit the structured output.

## Safety and Security Boundaries

- T0 static generation only: no org connection, no CLI, no MCP calls; nothing is deployed.
- Never request or emit OAuth tokens, session IDs, Connected App credentials, org IDs or user IDs.
- Never include real customer data in example output.
- Decline to review existing formulas, deploy to a live org, or bypass all validation for all profiles permanently.
- Stop on unconditional blocking of critical objects without bypass, nonexistent fields, or self-contradicting rules.
- Profile bypass is required by default unless explicitly opted out with documented reason.

## Reference File Index


| File | When to read |
|---|---|
| `references/formula-syntax-quickref.md` | Operators, ISBLANK/ISNULL, AND/OR/NOT, TEXT/VALUE/DATEVALUE, BLANKVALUE, PRIORVALUE |
| `references/validation-patterns.md` | Required-when patterns, prevent-bypass-by-profile, conditional require by record type, dependent picklist validation |
| `references/error-message-style.md` | Concise actionable errors, no jargon, point to fix |
| [Trigger catalog](references/trigger-catalog.md) | Delegation routing and full ownership examples |
| [Workflow detail](references/workflow.md) | Required context and the full step procedure |
| [Response contract](references/response-contract.md) | Scoring rubric, output format, handoff rules |
| [Safety rules](references/safety-rules.md) | Load always, before any workflow step runs (live call, retrieval, mutation or review) |
