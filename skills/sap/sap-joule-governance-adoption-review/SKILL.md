---
name: sap-joule-governance-adoption-review
description: "Review SAP Joule generative AI copilot governance and adoption risk: scope grounding and boundary configuration, data access boundaries per business role, prompt and response auditability, role-aware answer configuration, hallucination and over-trust risk, and change management and adoption readiness. Does not access live Joule sessions or production data."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: ai
  lifecycle: experimental
---

# SAP Joule Governance and Adoption Review

## Purpose

Assess the governance posture and adoption risk of SAP Joule, the generative AI copilot embedded across SAP S/4HANA Cloud, SAP SuccessFactors, SAP Ariba, SAP BTP, and other SAP solutions. Review Joule scope grounding and boundary configuration: whether Joule's skill and action scope is restricted to approved business processes, whether unapproved or overly broad skill activations exist, and whether the grounding sources for Joule responses are controlled and classified. Assess data access boundaries per business role: whether Joule respects the underlying SAP role and authorization model when surfacing data, whether it can expose data beyond what the user is authorized to see in the underlying application, and whether cross-application data access via Joule is governed. Review prompt and response auditability: whether Joule interactions are logged, whether log access is role-restricted, and whether logs provide sufficient audit trail for compliance. Assess role-aware answer configuration: whether Joule delivers contextually appropriate answers based on the user's business role and whether misconfigured role context can cause over-disclosure of business data. Evaluate hallucination and over-trust risk: whether users are trained to validate Joule outputs, whether Joule is used in decision flows that require human verification, and whether outputs for regulated processes carry appropriate disclaimers. Review change management and adoption readiness: governance policies for Joule rollout, user training coverage, acceptable-use policy existence, and feedback and monitoring mechanisms. Does not access live Joule sessions, execute Joule skills, or process production business data.

## When to use

Use this skill when the user asks to:

- review Joule skill activation scope: which Joule skills and actions have been enabled for each connected SAP solution, whether skill scope aligns with approved business processes, and whether any enabled skills allow write-back or state-mutation actions without an additional confirmation step,
- assess Joule data access boundary governance: whether Joule enforces the underlying SAP authorization model (S/4HANA authorization objects, SuccessFactors RBP, Ariba permission groups) when responding to data queries, and whether cross-application Joule capabilities expose data across systems beyond what the user is authorized to see in each system individually,
- evaluate Joule prompt and response audit log configuration: whether Joule interaction logs are enabled, where logs are stored, what data is captured (prompt text, response text, user context, timestamp, session ID), who can access logs, and whether log retention meets the organization's audit and compliance requirements,

## When not to use

- When the request requires accessing a live Joule session, executing Joule skills in a connected SAP system, or reviewing actual Joule interaction logs — this skill reviews configuration documentation, governance policies, training materials, and written descriptions only.
- When the request is about SAP AI Core or Generative AI Hub governance for custom AI pipelines built by the organization rather than the Joule copilot product — use `sap-ai-core-generative-ai-hub-governance`.
- When the request is about the underlying SAP S/4HANA or SuccessFactors authorization model in isolation, not in the context of Joule data access boundaries — use `sap-security-iam-grc-sod-review` or `sap-successfactors-hr-process-risk-review`.
- When the request is about BTP account-level governance unrelated to Joule capability activation — use `sap-btp-governance-review`.

## Does not touch live systems

This skill operates on user-provided Joule configuration documentation, skill activation lists, data access boundary descriptions, audit log configuration summaries, acceptable-use policy documents, training material descriptions, and written governance posture descriptions. It does not access any live Joule session, execute Joule skills, query Joule interaction logs, or connect to any underlying SAP system (S/4HANA, SuccessFactors, Ariba, BTP). All live inspection is out of scope.

## Operating rules digest

- Classify governance findings by domain before recommending. Every finding must be assigned to a governance domain (Scope Grounding / Data Access Boundary / Auditability / Role-Aware Configuration / Hallucination and Over-Trust Risk / Change Management) before remediation is proposed.
- Write-back and mutation skills require explicit confirmation steps. Any Joule skill or action that can create, update, or delete records in an underlying SAP system (purchase orders, employee data, financial postings) without an explicit user confirmation step is a `high` governance finding. Automated mutation without confirmation creates audit trail gaps and irreversible state changes.

## Live-environment rules

**This skill does not touch live systems.** There is no Joule session access, Joule skill execution, Joule interaction log query, or connection to any underlying SAP system (S/4HANA, SuccessFactors, Ariba, BTP) in this skill's execution path. Users must supply configuration documentation, governance policy descriptions, or written assessments of the Joule deployment for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — Joule governance domain taxonomy, risk classification, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common Joule governance mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Joule product documentation, SAP BTP AI governance, and SAP Trust Center references.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: governance domain(s) in scope (Scope Grounding / Data Access Boundary / Auditability / Role-Aware Configuration / Hallucination and Over-Trust Risk / Change Management) and specific finding(s) per domain.
- **Refusal / escalation triggers**: if live Joule session access, interaction log review, or skill execution is required to complete the governance assessment, state that clearly and do not proceed. If a data access boundary breach is confirmed, escalate to the security and data protection team before continuing.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
