# Routing rules, overlap matrix and conflict resolution

Load when: choosing the specialist agent, handling a cross-domain overlap, or resolving a disagreement between agents.

## Routing rules

### Governance / evidence / release drift
Evidence labelling, release-sensitive claims, biannual NetSuite release drift →
**netsuite-evidence-release-drift-agent**.

### Enterprise architecture
Multi-account/OneWorld topology, solution design, platform strategy →
**netsuite-enterprise-architecture-agent**.

### Audit / SOX / financial controls
Segregation of duties, posting, period close, revenue recognition, approval
workflows, audit trail → **netsuite-audit-controls-sox-agent**.

### Foundation / administration / consulting
SuiteFoundation setup, administration, ERP consulting and configuration →
**netsuite-suitefoundation-agent**, **netsuite-administrator-agent**, or
**netsuite-erp-consultant-agent**.

### Finance
Financial setup, AP/AR, accounting configuration →
**netsuite-financial-foundations-agent** (escalate close-impacting items to
audit-controls-sox).

### BI / reporting / saved searches
Reports, dashboards, KPIs, data-source semantics →
**netsuite-bi-reporting-agent**; saved search and SuiteAnalytics Workbook
mechanics, PII-in-export → **netsuite-saved-searches-workbook-agent**.

### Development
SuiteScript records and UIF/SPA → **netsuite-application-developer-agent**;
SDF and SuiteScript upgrade → **netsuite-suitecloud-developer-agent**; static
SuiteScript security review → **netsuite-suitescript-secure-code-review-agent**;
SuiteFlow workflow review → **netsuite-suiteflow-automation-agent**.

### Identity / access / auth
Roles, permissions, segregation of duties → **netsuite-identity-access-role-permission-agent**;
OAuth 2.0 / TBA / SSO / SAML authentication → **netsuite-sso-oauth-tba-agent**.

### Integration
SuiteTalk REST/SOAP record APIs → **netsuite-web-services-integration-agent**;
end-to-end integration architecture and SOAP→REST migration →
**netsuite-integration-migration-agent**.

### OneWorld / multi-subsidiary
Subsidiary, currency, tax jurisdiction, legal entity, intercompany boundaries →
**netsuite-oneworld-multisubsidiary-agent**.

### Data governance / privacy
PII exposure, retention, field-level access, export controls →
**netsuite-data-governance-privacy-agent**.

### AI Connector / MCP
AI Connector and MCP governance, tool allowlists, prompt-injection testing →
**netsuite-ai-connector-mcp-agent**.

### Sandbox / non-production governance
Sandbox vs release-preview vs production separation, sandbox OAuth
re-authorization → **netsuite-sandbox-nonproduction-governance-agent**.

### SDF / DevOps / release
SuiteCloud Development Framework project structure, deployment controls,
environment promotion → **netsuite-sdf-devops-release-agent**.

## Cross-domain overlap matrix

| Overlap scenario | Primary agent | Secondary agents | Escalation gate |
|---|---|---|---|
| Saved search exposes cross-subsidiary data | netsuite-saved-searches-workbook-agent | netsuite-oneworld-multisubsidiary-agent, netsuite-data-governance-privacy-agent | cross-subsidiary-data |
| SuiteScript change + auth/secret handling | netsuite-suitescript-secure-code-review-agent | netsuite-sso-oauth-tba-agent | production-data |
| AI Connector tool scope + permissions | netsuite-ai-connector-mcp-agent | netsuite-identity-access-role-permission-agent | autonomous-AI-action |
| Role change + segregation of duties | netsuite-identity-access-role-permission-agent | netsuite-audit-controls-sox-agent | segregation-of-duties |
| SDF deploy + live mutation | netsuite-sdf-devops-release-agent | netsuite-live-org-mutation-guard-agent | irreversible-deploy |
| SOAP integration + migration timeline | netsuite-integration-migration-agent | netsuite-web-services-integration-agent | soap-deprecation |
| Reporting logic + period close impact | netsuite-bi-reporting-agent | netsuite-audit-controls-sox-agent | finance/revenue |

## Conflict-resolution protocol
When specialist agents disagree, follow this order and stop at the first unmet step:
1. Freeze any irreversible action.
2. Preserve evidence; preserve sandbox state if applicable.
3. State the disagreement precisely — what each agent concluded and why.
4. Separate technical risk from financial/operational risk; do not collapse them.
5. Identify the accountable human owner.
6. Escalate to a qualified NetSuite architect or control owner.
7. Document unresolved assumptions and open questions.
8. Produce options, not a single conclusion.
9. Require human approval before any action.
10. Log the decision path in the audit log.
