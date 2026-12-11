---
name: sap-audit-evidence-packaging
description: Package and structure audit evidence for SAP controls covering Segregation of Duties, change management, access management, and financial controls. Defines evidence taxonomy, maps controls to evidence artifacts, establishes chain-of-custody and redaction requirements, and aligns evidence packages to SOC 2, ISO 27001, SOX, and GxP frameworks. Does not touch live systems and never includes secrets, credentials, or personal identifiable information in evidence packages.
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: compliance
  lifecycle: experimental
---

# SAP Audit Evidence Packaging

## Purpose

Structure, classify, and package audit evidence for SAP system controls to support internal audit, external audit, and regulatory compliance assessments. Define an evidence taxonomy aligned to SAP control domains. Map controls to the specific evidence artifacts required to demonstrate control effectiveness. Establish chain-of-custody requirements and redaction rules for evidence that contains sensitive system or personal data. Assess evidence reproducibility and advise on gaps. Align evidence packages to the requirements of SOC 2 Type II, ISO/IEC 27001, SOX ITGC, and GxP (21 CFR Part 11 / EU Annex 11) frameworks. Does not connect to any live SAP system, never requests or accepts credentials, and never includes secrets, credentials, personal identifiable information, or customer data in evidence packages.

## When to use

Use this skill when the user needs to:

- define an evidence taxonomy for a SAP audit: which artifact types constitute valid evidence for each SAP control domain (SoD, access management, change management, financial controls),
- map specific SAP controls from a control framework (SOX ITGC, SOC 2 CC6/CC8, ISO 27001 A.9, GxP Annex 11) to the concrete evidence artifacts that demonstrate their effectiveness,
- structure an evidence package for a specific control: what to collect, how to label it, what metadata to include, and how to maintain chain-of-custody,

## When not to use

- When the user needs live enumeration of SAP system configuration to gather evidence — use `sap-live-readonly-landscape-discovery` or `sap-live-readonly-identity-trust-discovery` for read-only live evidence gathering.
- When the user needs SoD conflict review or IAM posture assessment rather than evidence packaging — use `sap-security-iam-grc-sod-review`.
- When the request is about implementing SAP GRC Access Control rulesets or configuring audit log settings — this skill is advisory and evidence-packaging focused, not implementation focused.
- When the request is about non-SAP control evidence packaging or general compliance framework interpretation without SAP-specific context.

## Does not touch live systems

This skill operates on user-provided evidence artifacts, control descriptions, audit scope descriptions, control framework excerpts, and written descriptions of the SAP landscape. It does not connect to any SAP system, BTP subaccount, GRC Access Control instance, ABAP system, S/4HANA tenant, or audit log service. All live evidence gathering is out of scope.

## Operating rules digest

- Gaps are findings. A control that lacks sufficient evidence to demonstrate effectiveness is a gap finding. Classify gaps by severity: a control with no evidence is `critical`; a control with partial evidence is `high`; a control with evidence that does not cover the full audit period is `medium`.

## Live-environment rules

**This skill does not touch live systems.** There is no SAP system API call, GRC Access Control connection, BTP subaccount access, ABAP RFC call, audit log service query, or S/4HANA tenant access in this skill's execution path. Users must supply evidence artifacts, control descriptions, and audit scope information for this skill to advise on packaging, redaction, and framework alignment.

**This skill never includes in any output**:
- Passwords, API keys, OAuth tokens, or credentials of any kind
- SAML signing certificate private keys or X.509 private keys
- Personal identifiable information: employee names, employee IDs, national identification numbers, salary data, or health data
- Customer confidential data or customer personal data
- BTP service key values, client secrets, or connection strings with embedded credentials

If a user-provided evidence artifact contains any of the above, advise on redaction before including any excerpt in this skill's output.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — evidence taxonomy, control-to-evidence mapping structure, chain-of-custody format, output contract.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, redaction requirements, common audit evidence mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP GRC documentation, SAP audit and compliance guides, SOC 2, ISO 27001, SOX ITGC, and GxP references.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

Return, at minimum: problem classification, evidence used, risk level, recommended action, refusal / escalation triggers, business impact and next verification step.
- **Refusal / escalation triggers**: if live SAP system access, GRC report extraction, or audit log query is required to complete the evidence package, state that clearly and direct to `sap-live-readonly-landscape-discovery` or `sap-live-readonly-identity-trust-discovery` for the evidence gathering step.
