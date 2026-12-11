---
name: salesforce-apex-test-runner-skill
description: "Executes Apex tests against a connected SANDBOX org via sf apex run test, parses results and coverage delta, identifies failures with stack traces, and suggests fixes. T1 read-only runtime (sandbox-only). Production org targets are HARD REFUSED before any API call. TRIGGER when: user wants to run Apex tests, execute a test class, check test coverage, diagnose test failures, or validate coverage before deployment. Trigger phrases: run apex tests, execute test class, test my changes, check test coverage, why is my test failing. DO NOT TRIGGER when: user needs to generate test classes (use salesforce-apex-test-generator-skill), debug without running tests (use salesforce-apex-log-analyzer-skill), static code review of test code (use salesforce-apex-lwc-code-review-skill), or user needs a deployment (use salesforce-deployment-validator-skill)."
license: MIT
allowed-tools: Bash(sf apex run test:*) Bash(sf org display:*) Bash(sf apex get test:*) Read Grep Glob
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
    required: ["View Setup and Configuration", "View All Data (sandbox-only)"]
    denied: ["ModifyAllData", "ViewEncryptedData", "ModifyMetadata", "AuthorApex", "ManageConnectedApps"]
---

# salesforce-apex-test-runner-skill

T1 read-only runtime skill for Apex test execution against a connected **sandbox** org.
This skill runs tests, reads coverage, and diagnoses failures — it does not write code,
deploy metadata, or touch production orgs. The **View All Data** permission is required
by `sf apex run test` per Salesforce platform behavior; this permission must be granted
only on the sandbox-only service account and NEVER on a production-eligible account.

## When This Skill Owns the Task

Use `salesforce-apex-test-runner-skill` when the work requires **live test execution**:

- "Run the AccountServiceTest class in my sandbox"
- "Execute all local tests before deployment"
- "My test is failing with a governor limit error — run it and show me the stack trace"

Delegate elsewhere for test authoring, production Apex, log analysis, static review or deployment (table in references).

Confirm target org alias and type, test scope, test level and goal before any run.

## Recommended Workflow

1. Verify org alias and type; confirm the Connected App allowlist.
2. Run the targeted test set and retrieve async results.
3. Parse results and diagnose failures (references/failure-diagnosis.md).
4. Emit sanitized results with the audit envelope and recommend next steps.

## Safety
- T1 read-only runtime, sandbox only: no code mutation, deploy or record creation outside test context.
- View All Data is required by sf apex run test; grant it only on a sandbox-only service account, never production.
- Scopes api and refresh_token only; redact IDs and tokens before emission; never skip redaction.
- Stop if org type is unknown, the audit envelope is incomplete, or View Setup and Configuration is missing.

## HARD REFUSAL — Production Org Targets

**If the target org is identified as production, stop immediately and do not execute any
`sf apex` command.**

## Reference File Index

| File | When to read |
|---|---|
| `references/cli-commands.md` | sf apex run test variants, --test-level options, --result-format, --wait, async retrieval |
| `references/coverage-analysis.md` | Coverage percentage interpretation, 75% requirement, line vs branch coverage, per-class gap analysis |
| `references/failure-diagnosis.md` | Common Apex test failure patterns: DML on setup, governor limits, callouts in tests, async test gotchas |
| [workflow-and-context](references/workflow-and-context.md) | Load when: gathering context or running the test execution steps |
| [quality-rubric](references/quality-rubric.md) | Load when: scoring the run |
| [output-contract](references/output-contract.md) | Load when: shaping the audit envelope and output |
| [triggers-and-handoff](references/triggers-and-handoff.md) | Load when: deciding ownership, delegating or handing off |
| [safety-rules](references/safety-rules.md) | Load when: always before running any sf apex command |
