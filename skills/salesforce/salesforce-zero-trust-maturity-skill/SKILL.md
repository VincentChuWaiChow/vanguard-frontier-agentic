---
name: salesforce-zero-trust-maturity-skill
description: 'Use this skill when Salesforce deployment zero-trust readiness must be evaluated against NIST SP 800-207 ZTA principles — covering continuous verification configuration, MFA and Always-On MFA status, OAuth token lifetimes, session re-authentication triggers, certificate lifecycle health, CA-signed vs. self-signed certificate posture, mTLS enforcement for external integrations via Named Credentials, contextual risk scoring via Transaction Security Policies, and Event Monitoring behavioral baselines. Trigger phrases: "assess zero-trust maturity", "review Salesforce zero trust", "evaluate continuous verification", "check certificate lifecycle", "audit mTLS configuration", "review adaptive authentication". Do not use when network or infrastructure policies are the focus (use salesforce-infrastructure-audit-skill), when identity and IAM permissioning is the focus (use salesforce-permission-model-review-skill), or when a live deployment or change approval is needed (use salesforce-live-change-approval-protocol). Works from sanitized config exports only; never requests live org access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-21"
  category: security
  lifecycle: experimental
---

# Salesforce Zero Trust Maturity Skill

## Purpose
This skill evaluates Salesforce deployment zero-trust readiness using NIST SP 800-207 ZTA principles across five pillars: Device, Network, Application, User, and Automation. It reviews continuous verification configuration, certificate lifecycle health, mTLS enforcement for external integrations, adaptive authentication triggers via Transaction Security Policies, and behavioral baseline coverage via Event Monitoring. It produces a pillar-scored ZTA maturity assessment with a prioritized gap register. It does not access live orgs or execute API calls.

## When to use
- Zero-trust architecture compliance is required for a regulatory audit or certification.
- Certificate expiry or rotation schedule gaps need to be identified before a security review.
- mTLS configuration for Named Credentials or external service integrations must be assessed.
- Adaptive authentication and Transaction Security Policy coverage is being reviewed.
- Event Monitoring behavioral baseline presence must be confirmed or documented.
- An overall NIST ZTA pillar score is needed to benchmark Salesforce deployment maturity.

## When not to use
- Network access policies, IP allowlisting, sandbox isolation, or Hyperforce controls — use `salesforce-infrastructure-audit-skill`.
- Identity and IAM permission model review (profiles, permission sets, sharing) — use `salesforce-permission-model-review-skill`.
- Live deployment or change approval workflow — use `salesforce-live-change-approval-protocol`.
- Full org posture assessment combining all domains — use `salesforce-org-assessment-skill`.


## Workflow

1. Confirm the minimum payload: MFA, OAuth, session, certificate, Named Credential, Transaction Security Policy and Event Monitoring exports.
2. Review continuous verification, certificate lifecycle, mTLS and adaptive access controls.
3. Score the five NIST ZTA pillars and assemble the risk register.
4. Emit the maturity findings; hand off per the handoff rules.

## Safety and Security Boundaries

- Read-only static review; never request live org access or API credentials.
- Sanitized inputs only; refuse any input containing credentials or private key material.
- Never request secrets, OAuth tokens, session IDs, MFA seeds or customer PII; never output certificate private keys or thumbprints.
- Stop and require immediate human action on certificate expiry within 7 days in production, or never-expiring refresh tokens on a sensitive production connected app.
- Pillar scores are advisory; remediation requires human-authorized change management and compliance needs a qualified assessor.

## References

- [Minimum payload and workflow](references/workflow.md) - Load when: running an assessment.
- [Output format and handoff](references/response-contract.md) - Load when: producing the findings or handing off.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Continuous verification patterns](references/continuous-verification-patterns.md), [maturity scoring rubric](references/maturity-scoring-rubric.md) and [NIST ZTA pillars](references/nist-zta-pillars.md) - Load when: scoring a pillar.

