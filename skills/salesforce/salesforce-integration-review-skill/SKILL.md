---
name: salesforce-integration-review-skill
description: 'Use this skill when a Salesforce integration design must be reviewed for API choice, middleware position, retry and idempotency patterns, error queue design, observability, secret handling, OAuth scope minimization, named credential vs callout patterns, and MuleSoft vs point-to-point architecture. Trigger phrases: "review this Salesforce integration", "is this API design safe", "check OAuth scope for this integration", "review our MuleSoft pattern", "assess this Platform Events design". Do not use when Apex code quality (not integration design) is the focus (use salesforce-apex-lwc-code-review-skill), when a live integration change is being deployed (use salesforce-live-change-approval-protocol), or when marketing data flows are the subject (use salesforce-marketing-consent-review-skill). Works from sanitized integration design documents only; never requests live credentials or direct API access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: architecture
  lifecycle: experimental
---

# Salesforce Integration Review Skill

## Purpose
This skill reviews Salesforce integration designs for API choice, middleware
positioning, retry/idempotency, error queue design, observability, secret
handling, OAuth scope minimization, named credential patterns, and
MuleSoft vs point-to-point architecture decisions. It surfaces risks,
anti-patterns, and recommendations. It does not access live systems,
test endpoints, or request credentials.

## When to use
- An integration architecture is being designed or reviewed before build.
- An existing integration is being audited for security or reliability.
- A new API connection is being added and the design must be assessed.
- An incident has occurred and the integration design is under review.

## When not to use
- Apex code quality is the focus — use `salesforce-apex-lwc-code-review-skill`.
- Marketing data flow consent review — use `salesforce-marketing-consent-review-skill`.
- Live integration change deployment — use `salesforce-live-change-approval-protocol`.
- Full org posture — use `salesforce-org-assessment-skill`.

## Inputs and evidence
- Required inputs and evidence rules are in [Inputs and Evidence](references/inputs-and-evidence.md).

## Workflow
- Follow the ordered review steps in [Workflow](references/workflow.md); each step flags findings and feeds the risk register.

## Response
- Use the output structure, handoff fields and audit log fields in [Response Contract](references/response-contract.md).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs (replace with placeholders) before sharing in outputs.
- If design documents contain real credentials or endpoint secrets, stop and ask for sanitized version.

## Privilege / data handling rules
- Integration review is design-level only; do not carry actual API responses or payload samples.
- Integrations crossing regulated-data domains (HIPAA, PCI) must be flagged for compliance review.

## Stop conditions
- Design document contains live credentials, session tokens, or real API keys — stop and ask for sanitized version.
- Integration involves regulated-data cross-org transfer without a documented DPA — fire production-data-exposure gate.
- `full` OAuth scope detected in production — Critical finding; require immediate human review.

## Security notes
- Read-only static design review; never tests endpoints or requests live credentials.
- `full` OAuth scope is always a Critical finding in production integrations.
- Named Credentials are the required pattern for outbound callouts; deviations require documented justification.
- DPA obligations for cross-org data transfers must be verified with legal counsel.

## References
- [Workflow](references/workflow.md) — Load when: performing the review steps in detail.
- [Inputs and Evidence](references/inputs-and-evidence.md) — Load when: checking required inputs or the evidence behind a finding.
- [Response Contract](references/response-contract.md) — Load when: composing the output, handing off, or recording the audit log.
