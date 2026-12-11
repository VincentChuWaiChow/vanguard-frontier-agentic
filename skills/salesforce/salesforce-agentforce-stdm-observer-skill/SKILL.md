---
name: salesforce-agentforce-stdm-observer-skill
description: "Queries Salesforce Telemetry & Data Management (STDM) and Data Cloud for live Agentforce session traces, faithfulness scores, answer relevance scores, action invocation telemetry, and quality metrics under T1 least-privilege scope (api + refresh_token + cdp_query_api). Answers the production observability question: \"is my Agentforce agent working correctly right now?\" Operational counterpart to the static-review salesforce-agentforce-risk-review-skill. TRIGGER when: user asks for Agentforce session metrics, faithfulness scores, answer relevance, AI Evaluation results, action telemetry, STDM queries, agent performance KPIs, hallucination rates. Trigger phrases: \"how is my agent performing\", \"show STDM data\", \"agent observability\", \"agent telemetry\", \"AiAgentTagAssociation\", \"AiEvaluationDefinition results\", \"agentforce production metrics\". DO NOT TRIGGER when: user wants static configuration review (use salesforce-agentforce-risk-review-skill); when modifying agent configurations (T3 — escalate to salesforce-live-guard-agent); when Agent Script authoring is needed (out of Wave 4 scope, route to forcedotcom/sf-skills developing-agentforce reference)."
license: MIT
allowed-tools: Bash(sf data query:*) Bash(sf agent test:*) Bash(sf org display:*) Read Grep Glob Bash(sf api request:*) Bash(sf apex run:*)
metadata:
  author: "github: VincentChuWaiChow"
  version: 0.1.0
  updated: 2026-05-21
  category: operational
  lifecycle: experimental
  execution_tier: read-only-runtime
  mcp_servers: []
  oauth_scopes: ["api", "refresh_token", "cdp_query_api"]
  run_as_permissions:
    required: ["View Setup and Configuration", "Data Cloud Query API access"]
    denied: ["ModifyAllData", "ViewAllData", "ViewEncryptedData", "ModifyMetadata", "AuthorApex", "ManageConnectedApps", "Customize Application", "Manage Agentforce"]
---

# salesforce-agentforce-stdm-observer-skill

Production observability for Agentforce agents via STDM and Data Cloud. This skill
is a **live evidence reader**, not a configuration reviewer. It queries session
telemetry, quality scores, and action traces to answer: "Is my agent working
correctly right now?" It does not modify agents, configurations, or any org data.

**Verify-before-merge notice:** All Agentforce, STDM, Data Cloud, and Einstein
AI feature names evolve rapidly. Validate all product references, DMO field
names, and API structures against current official Salesforce documentation
before use in production.

## When This Skill Owns the Task

Use `salesforce-agentforce-stdm-observer-skill` when the goal is **live
production observability** for an Agentforce agent:

- "How is my Order Service agent performing over the last 7 days?"
- "Show me faithfulness and answer relevance scores for the Support agent"
- "Are there action invocation errors for the Case Routing agent?"

Delegate elsewhere for static review (risk-review skill) or any config change (salesforce-live-guard-agent).

## Recommended Workflow

1. Confirm target org alias, org type, agent, time window, metrics and sensitivity before any query.
2. Verify org connectivity and Data Cloud, then resolve the agent and tag.
3. Query aggregated STDM metrics first; drill into faithfulness only if warranted.
4. Sanitize output, emit the audit envelope, hand off anomalies.

## Safety
- T1 read-only runtime only: no DML, no agent or metadata mutation, scopes api, refresh_token, cdp_query_api.
- Aggregate metrics only: never emit session text, tokens, session IDs, raw record IDs or PII.
- Refuse and stop on: production org outside the Connected App allowlist, cross-tenant queries,
  Manage Agentforce granted, redaction skipped, incomplete audit envelope, or any mutation request.
- Route configuration changes and session content requests through salesforce-live-guard-agent (human approval).
- Regulated verticals (Health Cloud, Financial Services Cloud) escalate to salesforce-compliance-privacy-agent.

## Reference File Index

| File | When to read |
|---|---|
| `references/stdm-queries.md` | STDM query patterns, SOQL/SQL examples, Apex service methods, Data Cloud `cdp_query_api` scope, anti-patterns |
| `references/observability-rubric.md` | Thresholds for faithfulness, relevance, error rate, abandonment; escalation matrix |
| `references/privacy-redaction.md` | Agentforce-specific redaction rules, session content policy, human-in-the-loop path |
| [safety-rules](references/safety-rules.md) | Load when: always, before any workflow step runs (live call, retrieval, mutation or review) (T1 contract, refusal triggers, redaction, stop conditions) |
| [workflow-and-context](references/workflow-and-context.md) | Load when: gathering context or running the STDM query steps |
| [output-contract](references/output-contract.md) | Load when: scoring the run or shaping the audit envelope and output |
| [handoff-and-triggers](references/handoff-and-triggers.md) | Load when: deciding ownership, delegating, or handing off anomalies |
