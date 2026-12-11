---
name: sap-data-privacy-analytics-ai-protocol
description: Cross-functional coordination protocol governing data privacy, analytics, and AI governance handoffs in SAP landscapes. Covers PII in Datasphere data products, analytics exports from SAP Analytics Cloud, RAG pipelines, embedding generation, prompt logging, SAP Generative AI Hub usage, Joule adoption, and model outputs that could leak sensitive business data. Defines data classification, consent and purpose limitation gates, approval requirements, and audit packaging. Never mutates live systems and never bypasses any guarded-mutating gate.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: compliance
  lifecycle: experimental
---

# SAP Data Privacy Analytics AI Protocol

## Purpose

This skill defines the cross-functional coordination and handoff contract between Data Privacy, Analytics, and AI Governance functions when SAP analytics or AI workloads involve personal data, sensitive business data, or outputs that could leak confidential information. It establishes data classification gates, consent and purpose limitation requirements, approved data flow paths for AI pipelines, logging and retention obligations for AI interactions, and approval requirements before sensitive data enters any analytics export, embedding pipeline, RAG index, or generative AI prompt.

This is a governance coordination document. It does not mutate any Datasphere space, SAP Analytics Cloud model, AI Core deployment, Generative AI Hub configuration, or Joule skill. All mutations remain gated behind the relevant guarded-mutating operator agents. No guarded gate is bypassed.

## When to use

Invoke this protocol when any of the following trigger conditions apply:

- **PII in analytics pipelines**: A Datasphere data product, SAP Analytics Cloud story, or exported dataset includes columns that contain or could derive personal identifiable information (name, email, employee ID, national ID, HR attributes, financial account identifiers, or any combination that constitutes indirect PII).
- **Sensitive business data in analytics exports**: Analytics exports from SAP Analytics Cloud, Datasphere, or integrated data sources include revenue forecasts, M&A pipeline data, margin data, compensation benchmarks, or any data classified as confidential or restricted under the organization's data classification policy.
- **RAG pipeline data ingestion**: A retrieval-augmented generation pipeline is being designed or reviewed that would index Datasphere data products, SAP Analytics Cloud content, ERP master data, or HR data for use as grounding context for a large language model.

## Redaction policy (digest)

Sensitive data elements must be treated as follows before evidence is shared across functions or included in audit documentation:

- **PII in data flow diagrams**: Replace specific field values with data type labels (e.g., `[EMAIL]`, `[EMPLOYEE_ID]`, `[SALARY]`). Include field names and classification levels, not actual data values.


## Irreversible-action gate (digest)

The following actions are classified as irreversible or high-consequence and must not proceed without the approvals listed:

This protocol does not execute any of these actions. It surfaces the required approvals and routes the action to the appropriate advisory output; execution remains with the relevant operator agent or system administrator.

## Refusal conditions

This protocol and all participating agents must refuse the following requests:

- Approving the indexing of PII or sensitive business data into a RAG pipeline without documented Data Privacy Officer approval and confirmed legal basis.
- Sharing unredacted system prompt content containing confidential business data with operational teams.
- Confirming that an AI deployment is "privacy compliant" without a completed data flow assessment and Data Privacy Officer sign-off.
- Bypassing any irreversible-action gate listed in this protocol.
- Accepting verbal approval for any cross-function data governance action.
- Advising that prompt logs containing PII may be retained indefinitely — all prompt log retention must be bounded and consistent with the approved purpose and applicable data protection law.
- Recommending that a cross-border data transfer for AI inference proceed without a completed transfer impact assessment where GDPR or equivalent regulation applies.

## References

Load only when needed:

- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Safety rules](references/safety-rules.md) — Load when always, before any workflow step runs (live call, retrieval, mutation or review) (full redaction policy and irreversible-action list).
- [Participating agents](references/protocol-roles.md) — Load when deciding which advisory roles to activate.
- [Required evidence](references/required-evidence.md) — Load when checking that the activating party has supplied enough evidence.
- [Decision rights, escalation owners and approval requirements](references/decision-rights.md) — Load when naming approvers, escalation owners or approval forms.
- [Audit package](references/audit-package.md) — Load when closing a session or assembling the handoff package.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response.
