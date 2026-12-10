---
name: salesforce-agentforce-risk-review-skill
description: 'Use this skill when an Agentforce or Salesforce AI agent configuration must be reviewed for grounding quality, retrieval scope, action allowlist safety, human handoff design, hallucination containment, prompt injection surface, autonomous action boundary, audit logging, and model-risk controls. Trigger phrases: "review this Agentforce configuration", "assess the risk of this AI agent", "check the action allowlist for this agent", "review grounding and retrieval scope", "is this autonomous AI action safe". Do not use when the subject is a general Salesforce Flow or automation (use salesforce-flow-automation-review-skill), when a live Agentforce deployment is being pushed to production (use salesforce-live-change-approval-protocol), or when the focus is general Apex code quality (use salesforce-apex-lwc-code-review-skill). All Agentforce and Einstein feature names carryannotations; validate current terminology against official Salesforce documentation before use. Works from sanitized configuration exports only; never requests live org access.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: ai
  lifecycle: experimental
---

# Salesforce Agentforce Risk Review Skill

## Purpose
This skill reviews Salesforce Agentforce
and AI agent configurations for model-risk controls, grounding quality,
retrieval scope, action allowlist safety, human handoff design, hallucination
containment, prompt injection surface, autonomous action boundaries, and audit
logging. It exists because AI agents operating on live Salesforce data and
business processes carry unique risks — autonomous actions, scope creep, and
hallucination-driven errors can cause irreversible data changes or compliance
failures. It does not access live orgs or execute agent actions.

**notice:** All Agentforce, Einstein, Data Cloud, and
related AI feature names in this skill carry a verification requirement.
Salesforce AI product naming, feature availability, and configuration
interfaces evolve rapidly. Validate all product references against the
current official Salesforce documentation before use.

## When to use
- An Agentforce agent configuration is being reviewed before deployment.
- An AI agent's action allowlist has been expanded and must be risk-assessed.
- A human handoff design for an AI agent needs review.
- An AI agent has taken an unexpected action and the configuration must be analyzed.
- Model-risk controls for a Salesforce AI deployment must be documented.

## When not to use
- General Salesforce Flow or automation (not AI) — use `salesforce-flow-automation-review-skill`.
- Live Agentforce deployment to production — use `salesforce-live-change-approval-protocol`.
- Apex code quality (not AI configuration) — use `salesforce-apex-lwc-code-review-skill`.
- Marketing AI features (consent and data flow focus) — use `salesforce-marketing-consent-review-skill`.

## Workflow

Review each area in order and emit findings per area:
1. Grounding and retrieval scope; 2. Action allowlist; 3. Human handoff design.
4. Hallucination containment; 5. Prompt injection surface; 6. Autonomous action boundary.
7. Audit logging; 8. Model-risk controls.

## Safety
- Never request secrets, credentials, tokens, session IDs or customer PII; use placeholders.
- Configuration-level review only; regulated-data findings escalate to compliance review.

## Handoff
- Hand off via salesforce-case-capsule for any Critical finding.

## Stop conditions
- Agent configuration shows autonomous write access to regulated-data objects without human confirmation — fire autonomous-ai-action gate immediately.
- Action allowlist is effectively unbounded (default-permit) — Critical finding; recommend disabling agent until allowlist is defined.
- Audit logging is disabled in a production agent — Critical finding; escalate to human review before any agent invocation.
- Agent can modify its own configuration — Critical finding; stop and escalate.

## References
- [Inputs and evidence](references/inputs-and-evidence.md) - Load when: preparing the payload or judging evidence.
- [Review workflow](references/review-workflow.md) - Load when: performing the eight-area review.
- [Output format](references/output-format.md) - Load when: emitting findings.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Handoff and audit fields](references/handoff-and-audit.md) - Load when: handing off or writing the audit entry.

