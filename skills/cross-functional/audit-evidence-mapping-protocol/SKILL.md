---
name: audit-evidence-mapping-protocol
description: Use this skill when compliance controls must be mapped to audit evidence, when evidence collection, retention policy, and legal-hold status need to be assessed across Microsoft 365 workloads, or when an attestation package must be assembled for an auditor or regulator. Defines the end-to-end flow from control identification through evidence discovery, gap analysis, retention verification, legal-hold confirmation, and attestation sign-off. Does not serve as an authorization to release evidence to external parties; that requires a human compliance or legal owner. Does not replace qualified legal or audit counsel.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: compliance
  lifecycle: experimental
---

# Audit Evidence Mapping Protocol

## Purpose
This skill defines how compliance controls are traced to concrete audit evidence, how that evidence is validated for completeness and retention, and how an attestation package is assembled and handed off to the compliance or legal owner. It exists so that evidence gaps are surfaced before an audit begins, retention and legal-hold status are verified against Microsoft Purview policy, and every handoff carries a documented chain of custody. It does not authorize evidence release, does not replace legal or audit counsel, and does not modify retention policies or legal-hold configuration.

## When to use
- A compliance or audit team must map controls to evidence artifacts across Microsoft 365 workloads.
- Audit log retention status needs to be verified against organizational policy before a regulatory review.
- A legal hold must be confirmed or flagged as incomplete before an eDiscovery matter proceeds.
- An attestation package must be assembled from distributed evidence sources (Exchange, SharePoint, Entra ID, Dataverse).
- Evidence completeness gaps are suspected and must be inventoried before the auditor window opens.

## When NOT to use
- Evidence has already been assembled and validated — hand off directly to the compliance owner.
- The matter is an active legal proceeding requiring litigation-hold decisions — escalate to legal counsel immediately.
- A retention policy change or legal-hold placement is required — that is a production-impacting action and must be escalated to the Purview compliance administrator and the legal owner.
- The matter involves special-category personal data and jurisdiction is unknown — stop and escalate.

## Refusal triggers
- A request is made to delete, truncate, or shorten retention of in-scope evidence — refuse and escalate.
- A request is made to release evidence directly to an external auditor without human compliance owner sign-off — refuse.
- Credentials, tenant IDs, or personal data are requested to perform evidence discovery — refuse; work from sanitized signals only.
- Jurisdiction of regulated personal data is unknown — refuse to proceed; escalate.

## Handoff rules
- Every handoff carries: control ID list, evidence gap register, retention status summary, legal-hold status, privilege sensitivity label, privacy sensitivity label, open questions, and a do-not-do list.
- No agent transmits evidence to external parties. Human compliance owner authorizes all external transmissions.
- Post-handoff, the receiving agent or human confirms receipt and records the handoff in the audit log.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — participating agents, inputs required and evidence required. Load when preparing or scoping a run.
- [Workflow](references/workflow.md) — the numbered procedure with its escalation gates. Load when executing the protocol.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — gate conditions and actions, and the KPI list. Load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — step-by-step phases and the output contract. Load when producing the deliverable.

## References
- [Learn about auditing solutions in Microsoft Purview](https://learn.microsoft.com/purview/audit-solutions-overview)
- [Manage audit log retention policies](https://learn.microsoft.com/purview/audit-log-retention-policies)
- [Microsoft Purview eDiscovery solutions](https://learn.microsoft.com/en-us/purview/ediscovery)
- [Microsoft Purview Data Lifecycle Management](https://learn.microsoft.com/en-us/purview/data-lifecycle-management)
