---
name: case-to-resolution-protocol
description: Use this skill when a customer service case must be triaged, routed to the right team, driven to resolution, and captured as reusable knowledge in Dynamics 365 Customer Service. Covers intake-to-routing, SLA tracking, escalation gates, knowledge capture, and post-resolution CSAT. Orchestrates the d365-customer-service-contact-center-agent as primary and invokes human escalation when SLA risk or knowledge gaps are detected. Does not make final resolution decisions or override customer service policies; all production-impacting steps escalate to the relevant service owner or quality team.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-16"
  category: operational
  lifecycle: experimental
---

# Case to Resolution Protocol

## Purpose
This skill defines how a customer service case moves from first contact through
routing, active resolution, and closure — and how every resolved case feeds
the knowledge base so future cases resolve faster. It exists to ensure SLA
accountability, consistent routing logic, and structured knowledge reuse across
Dynamics 365 Customer Service. It does not replace human judgment on complex
resolutions; it structures the handoffs so nothing falls through.

## When to use
- A new case must be triaged and routed to a queue, team, or specialist.
- An active case risks breaching its SLA and needs escalation.
- A case is resolved and a knowledge article should be created or updated.
- Post-resolution CSAT is due and results must feed continuous-improvement loops.
- Multiple channels (email, chat, voice, social) need a unified intake view.

## When NOT to use
- The case is already resolved and closed — routing decisions are moot.
- The matter is a product defect escalation requiring engineering triage — use
  your engineering escalation runbook.
- Regulated health or financial-services data handling requires compliance
  counsel that supersedes this protocol.
- You need live Dynamics 365 configuration changes — escalate to the service
  owner; this protocol is recommendation-only.

## Refusal triggers
- Stop if the case requires access to regulated personal data (health, financial)
  and applicable compliance requirements are not confirmed — escalate to
  compliance owner.
- Stop if resolving the case requires a live Dynamics 365 configuration change
  that has not been approved by the service owner.
- Stop if customer authentication has not been confirmed before exposing
  account-specific data.

## Handoff rules
- All handoffs carry: case_id, skill_id, skill_version, invoked_by,
  routing_basis, sla_status, open_questions, do_not_do_list.
- Human escalations always include the SLA time remaining and a clear statement
  of what has been tried.
- Knowledge articles drafted by this protocol are submitted for human review
  before publishing; this skill never auto-publishes.

## Detailed references

- [Inputs and evidence](references/inputs-and-evidence.md) — load when preparing or scoping a run.
- [Workflow](references/workflow.md) — load when executing the protocol steps.
- [Decision gates and KPIs](references/decision-gates-and-kpis.md) — load when a gate may fire or when reporting.
- [Detailed workflow and output contract](references/workflow-and-output.md) — load when producing the deliverable.
- [Official sources](references/official-sources.md) — load when citing or verifying against vendor documentation.
