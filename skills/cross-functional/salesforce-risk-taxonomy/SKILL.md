---
name: salesforce-risk-taxonomy
description: 'Use this skill when a Salesforce matter must be assigned a standardized matter type, risk tier, or escalation gate before routing or handoff. Defines all matter types (org-config, automation, code, integration, security/IAM, data, sales/CPQ, service/SLA, experience-cloud, marketing/consent, agentforce-AI, analytics-metrics, slack-governance, industry-vertical, architecture, compliance, release-deploy, live-mutation), risk tiers (Critical/High/Medium/Low/Unknown), and escalation gates (production data exposure, guest-user expansion, autonomous AI action, finance/revenue logic, regulated-vertical, mass change, irreversible deploy). Trigger phrases: "classify this Salesforce risk", "what tier is this change", "does this trigger an escalation gate", "assign a risk rating to this Salesforce matter". Do not use when you need to route a matter to an agent (use salesforce-routing-protocol), when you need a structured handoff (use salesforce-case-capsule), or when you need to approve a live change (use salesforce-live-change-approval-protocol). This skill classifies risk; it does not assess compliance or give Salesforce advice.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: compliance
  lifecycle: experimental
---

# Salesforce Risk Taxonomy

## Purpose
This skill provides the shared vocabulary for classifying Salesforce matters by
type, risk tier, and escalation gate. It exists so that all Salesforce
specialist agents use consistent terminology when they classify, route, hand
off, and escalate matters. It does not assess compliance, give Salesforce
advice, or authorize any action.

## When to use
- A matter must be assigned a standardized type before routing or capsule creation.
- A risk tier must be determined for a proposed change, finding, or event.
- An escalation gate must be checked before a handoff or approval proceeds.
- Agents need shared vocabulary to avoid classification drift across sessions.

## When not to use
- You need to route the matter to an agent — use `salesforce-routing-protocol`.
- You need a structured handoff record — use `salesforce-case-capsule`.
- You need to approve or refuse a live org mutation — use `salesforce-live-change-approval-protocol`.
- You need to respond to a live data exposure event — use `salesforce-data-exposure-escalation-protocol`.

## Classification digest

- Assign `matter_type` values, then a `risk_tier`; Unknown must never be reclassified to Low without documented evidence.
- Check every escalation gate; a gate that fires is a hard stop.

## Redaction and privilege digest
- Never request secrets, credentials, tokens, session IDs or customer PII; replace org and user IDs with placeholders.
- Decline real credentials, org IDs or production data and ask for a sanitized version.
- Full wording: [Safety rules](references/safety-rules.md).

## Stop conditions
- Description contains live credentials, session tokens, or unredacted PII — stop and refuse.
- Matter type cannot be determined from available context — output Unknown tier and request clarification.
- Regulated-vertical scope is asserted but jurisdiction is unknown — escalate before classifying.

## Security notes
- This skill produces classification labels only; it does not authorize any change.
- Risk tier Unknown is a safe default; never suppress it to appear more conclusive.
- Escalation gates are hard stops, not suggestions. A gate that fires must pause the matter.

## References

- [Matter types](references/matter-types.md) — Load when assigning a matter_type.
- [Risk tiers and escalation gates](references/risk-tiers-and-gates.md) — Load when assigning a risk tier or checking whether an escalation gate fires.
- [Inputs, workflow, evidence, output and handoff](references/workflow-and-output.md) — Load when following the classification workflow, shaping the output, or handing off the classification.
- [Redaction and privilege rules](references/safety-rules.md) — Load when always, before classifying or sharing any matter output.
