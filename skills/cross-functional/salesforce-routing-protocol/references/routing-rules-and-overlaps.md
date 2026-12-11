# Routing rules, overlap matrix and conflict resolution

Load when: choosing the specialist agent, handling a cross-domain overlap, or resolving a disagreement between agents.

## Routing rules

### Admin / org-config
Declarative setup, org settings, sandbox management, permission sets,
profiles, sharing, OWD, role hierarchy, IP restrictions, session policy →
**salesforce-org-assessment-skill** or **salesforce-permission-model-review-skill**.

### Developer / code
Apex, LWC, triggers, async jobs, managed packages, ISV, API integration,
deployments → **salesforce-apex-lwc-code-review-skill**.

### Automation / process
Flow, validation rules, approval processes, Process Builder
,
record-triggered automation → **salesforce-flow-automation-review-skill**.

### Security / IAM
Permission topology, toxic combinations, guest-user exposure,
data classification, sharing rule widening, field-level security,
connected-app OAuth scopes → **salesforce-permission-model-review-skill**
AND **salesforce-data-exposure-escalation-protocol** (if triggered).

### RevOps / CPQ
Pricing rules, product catalog, quote configuration, CPQ
custom scripting, contract and order management → **salesforce-org-assessment-skill**
(risk register triage); escalate business-rule decisions to human RevOps owner.

### Marketing / consent
Marketing Cloud
data flows, consent
capture, preference centers, subscriber keys, SFMC
send classifications →
**salesforce-marketing-consent-review-skill**.

### Compliance / regulated verticals
Health Cloud
, Financial Services
Cloud
, Government Cloud
regulated-data requirements,
BAA/DPA obligations, audit requirements → **salesforce-org-assessment-skill**
plus external compliance counsel.

### AI / Agentforce
Agentforce
agent configuration,
Einstein
feature setup, autonomous
action scope, AI grounding and retrieval → **salesforce-agentforce-risk-review-skill**.

### Release / deploy
Change sets, unlocked packages, CI/CD pipelines, sandboxes,
destructive changes → **salesforce-release-readiness-skill**.

### Integration / middleware
REST/SOAP/Bulk/Streaming APIs, Platform Events
, CDC
, MuleSoft
, named credentials,
external services → **salesforce-integration-review-skill**.

### Metadata
Object model, custom fields, layouts, page layouts,
Lightning record pages
,
deprecated types → **salesforce-metadata-review-skill**.

## Cross-domain overlap matrix

| Overlap scenario | Primary agent | Secondary agents | Escalation gate |
|---|---|---|---|
| Permission widening + automation bypass | salesforce-permission-model-review-skill | salesforce-flow-automation-review-skill | data-exposure |
| Apex + integration secret handling | salesforce-apex-lwc-code-review-skill | salesforce-integration-review-skill | production data |
| Marketing + consent + regulated data | salesforce-marketing-consent-review-skill | external compliance counsel | regulated-vertical |
| Agentforce + permission scope | salesforce-agentforce-risk-review-skill | salesforce-permission-model-review-skill | autonomous-AI-action |
| Release + live mutation | salesforce-release-readiness-skill | salesforce-live-change-approval-protocol | irreversible-deploy |
| CPQ + finance logic | salesforce-org-assessment-skill | human RevOps + Finance owner | finance/revenue |
| Security + admin + code triangle | salesforce-permission-model-review-skill | salesforce-apex-lwc-code-review-skill | production data exposure |

## Conflict-resolution protocol
When specialist agents disagree, follow this order and stop at the first step
that is unmet:
1. Freeze any irreversible action.
2. Preserve evidence; preserve sandbox or scratch-org state if applicable.
3. State the disagreement precisely — what each agent concluded and why.
4. Separate technical risk from business/operational risk; do not collapse them.
5. Identify the accountable human owner.
6. Escalate to qualified Salesforce architect or technical lead.
7. Document unresolved assumptions and open questions.
8. Produce options, not a single conclusion.
9. Require human approval before any action.
10. Log the decision path in the audit log.
