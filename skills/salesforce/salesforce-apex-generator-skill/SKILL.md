---
name: salesforce-apex-generator-skill
description: "Generates production-grade Apex classes with Service-Selector-Domain layering, correct sharing models (with sharing / without sharing / inherited sharing per class type), async patterns (Queueable, Batchable, Schedulable), and governor-limit awareness. T0 static generation — no org connection required. TRIGGER when: user asks to write an Apex class or trigger, generate a service/selector/domain layer, create an async job, implement a REST resource, scaffold a .cls file, or port business logic to Apex. Trigger phrases: write apex class, generate apex trigger, create apex service, .cls file, implement queueable, create batch job. DO NOT TRIGGER when: live test execution needed (use salesforce-apex-test-runner-skill), generating test classes specifically (use salesforce-apex-test-generator-skill), debugging an existing class from log evidence (use salesforce-apex-log-analyzer-skill), or the user needs a live deployment (use salesforce-deployment-validator-skill)."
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

# salesforce-apex-generator-skill

T0 static code generation for production-grade Apex. This skill is a **forge**, not a
flashlight — it authors correct, deployable Apex with the right sharing model, governor-limit
safety, and security defaults for each class type. No org connection required.

## When This Skill Owns the Task

Use `salesforce-apex-generator-skill` when the work requires **authoring new Apex code**:

- "Write an AccountService class that queries all Accounts by owner"
- "Generate a Queueable that sends platform events for Order updates"
- "Create a Schedulable wrapper for a batch job"

Delegate elsewhere for tests, test runs, log debugging, deployment or code review (full table in the references).

Confirm class type, target objects, business goal, name, existing patterns and API version first.

## Recommended Workflow

1. Identify the class type and infer defaults (with sharing, public, ApexDoc, meta XML).
2. Choose the minimal pattern from references/apex-patterns.md and apply every hard-stop constraint.
3. Generate the .cls and .cls-meta.xml files.
4. Score against the rubric (revise below 80) and recommend a companion test class.

## Safety
- T0 static generation only: no org connection, no sf CLI or MCP calls, no OAuth, no secrets.
- Never hardcode Ids, credentials or session tokens; use Custom Metadata, Labels or Named Credentials.
- Every class declares a sharing keyword; `without sharing` needs documented justification.
- Refuse or explain on `@future` requests, FLS/CRUD bypass without acknowledgment, or hard-stop violations.
- Generated code is a draft: human review is required before any deployment.

## Reference File Index

| File | When to read |
|---|---|
| `references/apex-patterns.md` | Service-Selector-Domain pattern, sharing models, async patterns, type templates |
| `references/governor-limits.md` | Governor limit values, bulkification strategies, async fallback patterns |
| `references/security-defaults.md` | WITH SHARING default policy, USER_MODE, stripInaccessible, no hardcoded credentials |
| [workflow-and-context](references/workflow-and-context.md) | Load when: gathering context or generating a class step by step |
| [class-and-rules](references/class-and-rules.md) | Load when: choosing class type, sharing model, constraints or names |
| [quality-rubric](references/quality-rubric.md) | Load when: scoring a generated class |
| [output-format](references/output-format.md) | Load when: shaping the response |
| [triggers-and-handoff](references/triggers-and-handoff.md) | Load when: deciding ownership, delegating or handing off |
| [safety-rules](references/safety-rules.md) | Load when: always before generating code |
