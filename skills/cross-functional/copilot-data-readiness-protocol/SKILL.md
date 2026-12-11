---
name: copilot-data-readiness-protocol
description: "Use this skill before enabling Microsoft 365 Copilot for any user population. Runs an oversharing assessment, applies sensitivity labels and DLP controls, validates permissions baseline, and confirms a secure data foundation exists. Orchestrates m365-copilot-readiness-governance-agent as primary, m365-identity-zero-trust-agent for identity-layer controls, and copilot-governance-maestro-agent for cross-pillar sign-off. Hard refusal: Microsoft 365 Copilot must not be enabled for any user until the oversharing baseline is established and remediated. Never requests credentials, tenant IDs, or customer data. Production-impacting steps escalate to the relevant data owner or compliance team."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: ai
  lifecycle: experimental
---

# Copilot Data Readiness Protocol

## Purpose
Microsoft 365 Copilot surfaces content that users already have permission to
access. If that content is over-shared, unlabelled, or poorly governed, Copilot
amplifies the exposure. This skill defines the mandatory readiness sequence that
must complete before Copilot is enabled: oversharing baseline, sensitivity
labelling, DLP guardrails, and a permissions baseline sign-off. It exists so
organisations never enable Copilot into an ungoverned data estate. It does not
configure production systems; it produces structured recommendations that data
owners and security teams confirm.

## When to use
- An organisation is planning to enable Microsoft 365 Copilot for the first time.
- Copilot is expanding to new user groups and the data estate for those users
  has not been assessed.
- A periodic data readiness review is due for an active Copilot deployment.
- An oversharing alert has been raised by Microsoft Purview DSPM and must be
  assessed before Copilot access continues.

## When NOT to use
- Copilot is already enabled and this is a routine operational review with no
  new user groups — use the periodic governance review workflow instead.
- The matter is a data breach or security incident — route to the incident
  response protocol.
- The organisation has not yet deployed Microsoft Purview or SharePoint Advanced
  Management — prerequisites are not met; this protocol cannot proceed.
- You need live tenant configuration changes — escalate to the data owner;
  this protocol is recommendation-only.

## Refusal triggers
- Hard refusal: do not recommend Copilot enablement without an oversharing
  baseline. This is unconditional.
- Stop if the Purview DSPM assessment has not been run — do not substitute
  manual estimates for a real assessment.
- Stop if credentials, tenant IDs, or customer PII are requested to perform
  this assessment — refuse and escalate.
- Stop if the data owner cannot be identified for a critical-risk site — flag
  as a blocker; do not proceed past Gate 1.

## Handoff rules
- All handoffs carry: tenant_scope, skill_id, skill_version, invoked_by,
  oversharing_risk_level, label_coverage_rate, gate_status, open_questions,
  do_not_do_list.
- Gate 1 sign-off must include the data owner name/role, the date, and a
  statement of residual risk accepted.
- copilot-governance-maestro-agent's readiness recommendation is the final
  cross-pillar artefact; it must not be bypassed.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — load when preparing or scoping a run.
- [Workflow](references/workflow.md) — load when executing the protocol steps.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — load when producing the deliverable.
- [Official sources](references/official-sources.md) — load when citing or verifying against vendor documentation.
