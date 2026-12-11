---
name: salesforce-infrastructure-audit-skill
description: 'Use this skill when Salesforce infrastructure security posture must be audited — covering network security policies, trusted IP ranges, login IP ranges per profile, CSP Trusted Sites configuration, session security settings, sandbox isolation strategy, sandbox data-sensitivity alignment, Hyperforce deployment controls, and data residency commitments. Trigger phrases: "audit Salesforce infrastructure security", "review network policies", "check IP allowlist config", "assess sandbox isolation", "review session settings", "check Hyperforce security posture". Do not use when identity or IAM permissioning is the focus (use salesforce-permission-model-review-skill), when a live production change is being made (use salesforce-live-change-approval-protocol), or when zero-trust maturity scoring across NIST pillars is needed (use salesforce-zero-trust-maturity-skill). Works from sanitized config exports only; never requests live org access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-21"
  category: security
  lifecycle: experimental
---

# Salesforce Infrastructure Audit Skill

## Purpose
This skill conducts a structured security audit of Salesforce infrastructure controls — network access policies, session security settings, sandbox isolation, Hyperforce deployment configuration, and CSP Trusted Sites. It produces a tiered risk register of findings without accessing live orgs or executing API calls. It is the shared workflow called by all infrastructure security agents in the Salesforce agent catalog.

## When to use
- A compliance review or certification requires evidence of infrastructure security controls.
- Sandbox environments handle production-equivalent data and isolation must be verified.
- Network access policy, IP allowlisting, or CSP configuration is being assessed before audit.
- Hyperforce deployment region selection or data residency commitments need review.
- Session security settings (timeout, clickjack, HTTPS enforcement) are under scrutiny.

## When not to use
- Identity or IAM review (profiles, permission sets, sharing rules) — use `salesforce-permission-model-review-skill`.
- Live production configuration changes — use `salesforce-live-change-approval-protocol`.
- Zero-trust maturity scoring across NIST ZTA pillars — use `salesforce-zero-trust-maturity-skill`.
- Full org posture assessment combining all domains — use `salesforce-org-assessment-skill`.

## Inputs and evidence
- Required inputs and evidence rules are in [Inputs and Evidence](references/inputs-and-evidence.md).

## Workflow
- Follow the ordered review steps in [Workflow](references/workflow.md); each step flags findings and feeds the risk register.

## Response
- Use the output structure, handoff fields and audit log fields in [Response Contract](references/response-contract.md).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs before sharing in outputs.
- Do not include actual IP addresses in outputs; use range notation and CIDR width only.

## Privilege / data handling rules
- Works from schema-level exports and sanitized configs only.
- Sandbox findings involving regulated-data exposure must be flagged for compliance specialist review.
- Hyperforce data residency gaps in regulated industries (healthcare, finance) must trigger escalation review.

## Stop conditions
- Export contains live credentials, session tokens, or unredacted customer PII — stop and request sanitized version.
- Hyperforce data residency gap confirmed in a regulated industry with active data-localization obligation — stop, output ESCALATE, require compliance specialist review before continuing.
- Sandbox confirmed to contain unmasked production PII with external-vendor access — stop and require human review.

## Security notes
- Read-only static review; never requests live org access or API credentials.
- Sanitized inputs only; any input containing credentials or session tokens must be refused.
- Risk register is advisory; remediation requires human-authorized change management.
- CSP Trusted Sites wildcard entries are always at least High severity regardless of context.

## References
- [Workflow](references/workflow.md) — Load when: performing the review steps in detail.
- [Inputs and Evidence](references/inputs-and-evidence.md) — Load when: checking required inputs or the evidence behind a finding.
- [Response Contract](references/response-contract.md) — Load when: composing the output, handing off, or recording the audit log.
