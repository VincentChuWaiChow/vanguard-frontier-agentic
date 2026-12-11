# Triggers, Delegation and Handoff

Load when: deciding whether this skill owns a task, delegating, or handing off an anomaly.

**Adaptation note:** Query mechanics in this skill are adapted from the
`observing-agentforce` skill published by Salesforce in the
`forcedotcom/sf-skills` repository (Apache-2.0). Vanguard-specific additions
include the T1 least-privilege contract, structured audit envelope, explicit
aggregate-only output policy, and the handoff routing model.

- "What is the session abandonment rate for the HR Self-Service agent?"
- "Show me STDM session telemetry for the last 48 hours"
- "Is the agent hallucinating? What do the quality scores say?"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| Static review of agent configuration (topics, actions, instructions) | `salesforce-agentforce-risk-review-skill` |
| Agent is misconfigured and must be changed | T3 — requires human approval via `salesforce-live-guard-agent` |
| Compliance/privacy review of session data handling | `salesforce-compliance-privacy-agent` |
| General SOQL record queries unrelated to Agentforce | `salesforce-soql-explorer-skill` |
| Metadata export and schema inspection | `salesforce-metadata-fetcher-skill` |
| Authoring or editing `.agent` files | `developing-agentforce` (forcedotcom/sf-skills) |
| Agent performance degrades and a fix must be deployed | Route through `salesforce-live-guard-agent` for human approval |

## Handoff Rules

When metrics cross the thresholds in `references/observability-rubric.md`,
hand off to the appropriate skill with the sanitized output and audit
envelope as the payload.

| Finding | Hand off to | Payload required |
|---|---|---|
| Faithfulness drops below threshold | `salesforce-agentforce-risk-review-skill` | audit_envelope, aggregate_metrics, anomalies_detected |
| Answer relevance below threshold | `salesforce-agentforce-risk-review-skill` | audit_envelope, aggregate_metrics, anomalies_detected |
| Action error rate > 5% | `salesforce-agentforce-risk-review-skill` | audit_envelope, aggregate_metrics, error breakdown |
| A configuration change is proposed | `salesforce-live-guard-agent` | audit_envelope, change_proposal, anomalies_detected |
| Regulated-vertical session anomalies | `salesforce-compliance-privacy-agent` | audit_envelope, anomalies_detected, vertical_flag |
| General SOQL follow-up needed | `salesforce-soql-explorer-skill` | audit_envelope, specific query request |

Required handoff fields: `matter_id`, `audit_envelope`, `aggregate_metrics`
(summary — not raw session data), `anomalies_detected`, `assumptions`.

