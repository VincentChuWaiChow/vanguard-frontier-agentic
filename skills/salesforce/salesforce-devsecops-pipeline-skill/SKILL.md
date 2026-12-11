---
name: salesforce-devsecops-pipeline-skill
description: 'Use this skill when Salesforce development pipelines must be reviewed for DevSecOps compliance — covering Salesforce Code Analyzer (SCA) finding triage and false positive review, sandbox data governance and PII masking strategy, change impact analysis across metadata dependencies and downstream automation, CI/CD security gate requirements, and DevOps Center deployment governance. Trigger phrases: "review SCA findings", "triage code analyzer results", "assess sandbox data masking", "review change impact", "audit DevSecOps pipeline", "check CI/CD security gates", "review Salesforce DevOps". Do not use when Apex or LWC code patterns are the focus (use salesforce-apex-lwc-code-review-skill), when release readiness approval is needed (use salesforce-release-readiness-skill), when a live deployment is being executed (use salesforce-live-change-approval-protocol), or when permission model changes are under review (use salesforce-permission-model-review-skill). Works from sanitized exports and tool outputs only; never requests live org access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-21"
  category: delivery
  lifecycle: experimental
---

# Salesforce DevSecOps Pipeline Skill

## Purpose
This skill conducts a structured DevSecOps review of Salesforce development pipelines — including Salesforce Code Analyzer (SCA) finding triage, sandbox data governance and PII masking adequacy, change impact assessment across metadata dependencies and downstream automation, CI/CD security gate compliance, and DevOps Center deployment governance. It produces a prioritized remediation register without accessing live orgs or executing deployments. It is the shared workflow called by DevSecOps and pipeline governance agents in the Salesforce agent catalog.

## When to use
- SCA or PMD/ESLint/RetireJS findings from a pipeline run require structured triage and severity classification.
- Sandbox refresh governance and PII masking adequacy must be assessed before data is loaded.
- A change impact analysis is needed to identify metadata dependencies, downstream automation risk, and destructive change exposure.
- CI/CD pipeline security gate configuration must be reviewed against a minimum control baseline.
- DevOps Center deployment governance — work item traceability, approval gates, promotion rules — needs audit.

## When not to use
- Apex or LWC code pattern review (logic-level code review) — use `salesforce-apex-lwc-code-review-skill`.
- Release readiness approval gate with sign-off workflow — use `salesforce-release-readiness-skill`.
- Live deployment execution or change approval — use `salesforce-live-change-approval-protocol`.
- Permission model or sharing rule changes — use `salesforce-permission-model-review-skill`.
- Full org posture assessment combining all domains — use `salesforce-org-assessment-skill`.

## Inputs and evidence
- Required inputs and evidence rules are in [Inputs and Evidence](references/inputs-and-evidence.md).

## Workflow
- Follow the ordered review steps in [Workflow](references/workflow.md); each step flags findings and feeds the risk register.

## Response
- Use the output structure, handoff fields and audit log fields in [Response Contract](references/response-contract.md).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs, sandbox names before sharing in outputs.
- SCA output must not include hardcoded credentials or API keys found in code — stop and request sanitized version.

## Privilege / data handling rules
- Works from SCA tool output, sanitized pipeline configs, and metadata manifests only.
- Sandbox findings involving unmasked production data must be flagged for compliance specialist review.
- P1 SCA findings in Apex classes handling PII or financial data must trigger escalation review.
- Destructive change findings must be escalated to a change advisory board or equivalent human review.

## Stop conditions
- SCA output or pipeline config contains live credentials, session tokens, or unredacted customer PII — stop and request sanitized version.
- P1 Critical SCA finding confirmed on a production-bound deployment with no remediation plan — stop, output ESCALATE, require human review before continuing.
- Destructive change manifest confirmed for a production deployment without a documented rollback plan — stop and require change advisory board review.
- Full sandbox confirmed to contain unmasked production PII feeding a pipeline with no masking gate — stop and require compliance specialist review.

## Security notes
- Read-only static review; never requests live org access, executes deployments, or triggers pipeline runs.
- Sanitized inputs only; SCA outputs containing hardcoded credentials must be refused.
- Risk register is advisory; P1 blocking decisions and destructive change approvals require human authorization.
- RetireJS CVE findings reference public CVE records; applicability to the specific Salesforce runtime context requires qualified assessor confirmation.

## References
- [Workflow](references/workflow.md) — Load when: performing the review steps in detail.
- [Inputs and Evidence](references/inputs-and-evidence.md) — Load when: checking required inputs or the evidence behind a finding.
- [Response Contract](references/response-contract.md) — Load when: composing the output, handing off, or recording the audit log.
