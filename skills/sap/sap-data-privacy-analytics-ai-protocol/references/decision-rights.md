# Decision rights and approvals — SAP Data Privacy Analytics AI Protocol

Load when: naming approvers, escalation owners or approval forms.

## Decision rights

| Decision | Primary authority | Secondary approval required | Notes |
|---|---|---|---|
| Classify a data element as PII or sensitive | Data Privacy Officer (or delegate) | Data Owner confirmation | Classification is advisory input to all downstream decisions |
| Approve a data product for AI/analytics use with PII | Data Privacy Officer | Legal (if cross-border data transfer involved) | Required before data enters any RAG index or embedding pipeline |
| Approve a Generative AI Hub deployment for a business function | AI Governance lead | Data Privacy Officer review | Required before production deployment |
| Approve Joule activation for a new business function | AI Governance lead + Business Function owner | Data Privacy Officer (if HR or payroll data in scope) | Required before Joule grounding data scope is expanded |
| Approve an analytics export containing sensitive business data | Data owner | Business unit CISO review | Required for external or third-party destinations |
| Approve prompt logging that captures user context with PII | Data Privacy Officer | AI Governance lead | Logging configuration must meet retention and minimization requirements |
| Suspend or restrict a running AI deployment | AI Governance lead | CISO (if security risk) | Routes through sap-ai-core-genai-hub-governance-reviewer-agent advisory output; execution is separate |
| Approve a cross-border data transfer for AI training or inference | Legal + Data Privacy Officer jointly | — | Requires transfer impact assessment for GDPR-regulated data |

## Escalation owners

| Scenario | First escalation owner | Second escalation owner |
|---|---|---|
| PII discovered in production AI prompt logs without approved legal basis | Data Privacy Officer | Chief Privacy Officer / General Counsel |
| Sensitive business data (M&A, pricing) found in RAG index without data owner approval | Chief Information Security Officer | General Counsel |
| Generative AI model output reconstructs confidential data | AI Governance lead | CISO + Chief Privacy Officer |
| Cross-border data transfer for AI inference without transfer mechanism | Legal | Chief Privacy Officer |
| Joule grounding data includes HR compensation or performance data without HR and DPO approval | Data Privacy Officer | Chief People Officer |
| Prompt logs retained beyond approved retention period | Data Privacy Officer | Legal |
| Third-party analytics export containing undisclosed PII | Data Privacy Officer + Legal jointly | — |

## Approval requirements

All cross-function data governance actions under this protocol require written approval before execution. The audit package must include the approval record for every gate cleared.

Minimum approval quorum per action class:

- **Data classification decisions**: Data Privacy Officer sign-off with data owner confirmation.
- **AI pipeline approvals involving PII**: Data Privacy Officer + AI Governance lead.
- **Analytics export to external/third-party**: Data owner + CISO.
- **Cross-border data transfer for AI**: Legal + Data Privacy Officer jointly.
- **Joule or Generative AI Hub production deployment with sensitive grounding data**: AI Governance lead + Data Privacy Officer + (if HR data) HR lead.
