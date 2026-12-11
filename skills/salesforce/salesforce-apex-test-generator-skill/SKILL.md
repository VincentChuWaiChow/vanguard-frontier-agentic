---
name: salesforce-apex-test-generator-skill
description: "Generates Apex test classes with TestDataFactory patterns, Assert class usage, bulkification (200+ records), positive/negative/bulk test method separation, async test patterns (Test.startTest/stopTest), and proper @TestSetup usage. T0 static generation — no org connection required. TRIGGER when: user asks to write Apex test classes, create @isTest code, generate test setup data, scaffold test coverage for a class, or add a test class for a .cls file. Trigger phrases: write apex tests, test class for, @isTest class, test setup data, generate test coverage. DO NOT TRIGGER when: user wants to execute tests against a live org (use salesforce-apex-test-runner-skill), generating production Apex logic (use salesforce-apex-generator-skill), debugging test failures from log output (use salesforce-apex-log-analyzer-skill)."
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

# salesforce-apex-test-generator-skill

T0 static code generation for Apex test classes. This skill authors test coverage
that is **bulkified, assertion-rich, and factory-patterned** — the three qualities
most often missing from hand-rolled Apex tests. No org connection required.

## When This Skill Owns the Task

Use `salesforce-apex-test-generator-skill` when the work requires **authoring new test classes**:

- "Write tests for the AccountService class"
- "Generate a @isTest class for my Queueable job"
- "Create test setup data using TestDataFactory"

Delegate elsewhere for test runs, production class authoring, log analysis or deployment (table in references).

Confirm class under test, class type, SObjects, TestDataFactory availability, key behaviors and API version first.

## Recommended Workflow

1. Read the production class and design the test structure (positive, negative, bulk).
2. Plan TestDataFactory usage (see references/test-data-factory.md); author the test class.
3. Generate metadata XML, score against the rubric, and recommend a test runner pairing.

## Safety
- T0 static generation only: no org connection, no sf CLI or MCP calls, no OAuth, no secrets.
- Never emit hardcoded credentials, org Ids, session tokens or assertions on hardcoded record Ids.
- No SeeAllData=true unless the user gives a documented reason; use factory data only.
- Generated tests are drafts: coverage is estimated, not measured; run them via the test runner skill.

## Reference File Index

| File | When to read |
|---|---|
| `references/test-data-factory.md` | TestDataFactory pattern, builder pattern, field overrides, lazy init, duplicate rule handling |
| `references/assertion-patterns.md` | Assert class methods, error messages, multi-assert vs single, bulk assertion patterns |
| `references/async-testing.md` | Test.startTest/stopTest, mocking Schedulable/Batchable, HTTP callout mocks |
| [workflow-and-context](references/workflow-and-context.md) | Load when: gathering context or generating a test class step by step |
| [rules-and-naming](references/rules-and-naming.md) | Load when: choosing constraints or naming conventions |
| [quality-rubric](references/quality-rubric.md) | Load when: scoring a generated test class |
| [output-format](references/output-format.md) | Load when: shaping the response |
| [triggers-and-handoff](references/triggers-and-handoff.md) | Load when: deciding ownership, delegating or handing off |
| [safety-rules](references/safety-rules.md) | Load when: always before generating tests |
