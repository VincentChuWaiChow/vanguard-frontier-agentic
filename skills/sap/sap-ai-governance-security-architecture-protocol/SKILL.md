---
name: sap-ai-governance-security-architecture-protocol
description: Cross-functional coordination protocol governing handoff contracts between SAP AI Governance, Security, and Architecture. Activates on AI Core workloads, Generative AI Hub deployments, Joule governance events, RAG design reviews, prompt-injection risk, data-leakage risk, model-access control gaps, and auditability of AI-generated outputs. Advisory and audit only — no live mutation.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: ai
  lifecycle: experimental
---

# SAP AI Governance / Security / Architecture Protocol

## Purpose

This skill is a cross-functional coordination and handoff contract between four complementary advisory roles: SAP AI Core and Generative AI Hub governance review, Joule governance and adoption assessment, SAP security/IAM/GRC/SoD analysis, and SAP CAP architecture review. It defines when each role activates, what evidence each role requires before it can produce output, how findings are handed off between roles, who holds decision rights over AI workload deployments and access control changes, and what approval is required before any irreversible change is recommended to a downstream guarded-mutating operator.

This protocol never mutates. It never invokes or bypasses any guarded-mutating operator gate. It produces governance advisory packages, risk assessments, and escalation triggers only.

## When to use

Activate this protocol when one or more of the following conditions apply:

- An AI Core workload is being planned, deployed, or reviewed — including custom model deployments, fine-tuning jobs, inferencing endpoints, or resource group configurations on SAP AI Core.
- A Generative AI Hub integration is in scope — including proxy model consumption via the Generative AI Hub API, foundation model selection, token budget governance, or cost attribution for generative AI usage.
- Joule is being governed or adopted — including Joule skill configuration, Joule integration with SAP applications, scope of Joule access to SAP business data, and change management for AI-assisted business process execution.

## Redaction policy (digest)

All evidence submitted to this protocol must be redacted before processing:

- Remove all OAuth tokens, API keys, service keys, and AI Core resource group credentials.

This protocol does not store, persist, or transmit evidence artifacts or prompt content. Evidence is used only within the advisory session in which it is provided.

## Irreversible-action gate (digest)

The following actions are classified as irreversible or high-consequence and require explicit human approval before any recommendation is executed:

This protocol does not invoke any guarded-mutating operator gate. It produces a signed handoff package. A human must present that package to the appropriate operator gate and confirm approval before any mutation proceeds.

## Refusal conditions

This protocol refuses to proceed when:

- No AI workload description or architecture topology has been provided — advisory output without evidence is not reliable.
- A request is made to directly invoke any guarded-mutating operator gate from within this protocol — all operator gates are human-mediated only.
- Raw OAuth tokens, API keys, or AI Core resource group credentials are present in submitted evidence without redaction — request redaction before proceeding.
- A full system prompt containing proprietary business logic or internal instructions is submitted without redaction — accept only the minimum structural elements needed to assess governance risk.
- A request is made to recommend an irreversible action without identifying the human approver — the approver must be named before the package is finalized.
- A request is made to assess the safety or harmlessness of specific AI-generated content — this protocol assesses governance posture, not content safety of individual outputs.
- The trigger event is outside the scope defined in "When to use" — redirect to the appropriate protocol or skill.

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
