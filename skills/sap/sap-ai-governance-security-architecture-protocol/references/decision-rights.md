# Decision rights and approvals — SAP AI Governance / Security / Architecture Protocol

Load when: naming approvers, escalation owners or approval forms.

## Decision rights

| Decision | Owner | Protocol role |
|----------|-------|---------------|
| Approve AI Core model deployment to production | AI Platform Lead + CISO or delegate | Protocol produces risk assessment; human approves |
| Approve Generative AI Hub foundation model selection | AI Governance Board or delegate | Protocol produces model governance assessment; human approves |
| Approve Joule skill activation for a business process | Business Process Owner + Joule Governance Lead | Protocol produces scope and risk summary; human approves |
| Approve RAG grounding data pipeline to production | Data Owner + AI Platform Lead + Privacy Officer | Protocol produces data governance assessment; human approves |
| Approve role assignment to AI Core resource group | IAM Lead + AI Platform Lead | Protocol produces SoD and least-privilege finding; human approves |
| Remediate prompt injection risk in a deployed endpoint | AI Platform Lead + Security Lead | Protocol produces remediation recommendation; human approves and executes |
| Approve content filtering configuration | AI Platform Lead + CISO | Protocol produces configuration recommendation; human approves |
| Mandate auditability controls for AI-generated outputs | Compliance Officer + AI Governance Board | Protocol produces auditability gap assessment; human mandates controls |

## Escalation owners

- **AI Governance Board or delegate** — primary escalation point for foundation model selection, token budget governance, and AI policy compliance.
- **CISO or Security Lead** — escalation point for prompt injection risk, data leakage risk, model-access control gaps, and content filtering findings.
- **Data Protection Officer / Privacy Officer** — escalation point for PII in grounding data, GDPR-relevant AI processing, and cross-border data transfer in model inference.
- **Compliance Officer** — escalation point for regulatory compliance (EU AI Act categorization, SOX impact of AI-generated financial outputs, industry-specific AI governance).
- **AI Platform Lead** — escalation point for AI Core resource group design, Generative AI Hub configuration, and deployment governance.
- **Joule Governance Lead** — escalation point for Joule skill scope, business process impact of AI-assisted execution, and Joule adoption change management.
- **Enterprise Architect** — escalation point for CAP service design defects, RAG architecture risks, and AI workload topology findings.

## Approval requirements

| Action type | Minimum approvers | Approval form |
|-------------|------------------|---------------|
| Production model deployment | AI Platform Lead + CISO or delegate | Written sign-off in change record with risk assessment attached |
| Foundation model selection change | AI Governance Board | Board approval record with governance assessment |
| Joule skill data scope expansion | Business Process Owner + Privacy Officer | Written approval with data classification review |
| RAG grounding pipeline production promotion | Data Owner + AI Platform Lead + Privacy Officer | Written sign-off with data flow diagram attached |
| Content filtering configuration change | AI Platform Lead + CISO | Written approval with threat model reference |
| AI Core credential rotation | AI Platform Lead | Written approval with rotation procedure and consumer impact assessment |
