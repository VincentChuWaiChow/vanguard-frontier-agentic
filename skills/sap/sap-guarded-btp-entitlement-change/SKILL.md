---
name: sap-guarded-btp-entitlement-change
description: Change SAP BTP entitlements, quotas, and service plan subscriptions using a mandatory 17-step guarded mutation sequence covering classification, target global account and subaccount confirmation, criticality, requester, approver (platform-owner plus FinOps required), ticket, scope, read-only current state, diff of entitlement changes, blast radius (cost and dependent applications), rollback, post-change verification, and audit evidence. Refuses if any step is missing, if FinOps approval is absent for entitlement increases, or if a cost-impact assessment has not been produced. Use when a confirmed and approved BTP entitlement, quota, or subscription change must be executed under traceable controls.
allowed-tools: Read Grep Glob WebSearch WebFetch Bash
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: platform
  lifecycle: experimental
  execution_tier: mutating-runtime
---

# SAP Guarded BTP Entitlement Change

## Purpose

Change SAP BTP entitlements, service plan quotas, and service subscriptions in global accounts and subaccounts under a strict 17-step guarded mutation sequence. Every step must be completed, documented, and confirmed before the execution step is reached. If any step is absent, the entitlement change is refused until it is completed. This skill treats every BTP entitlement increase, quota adjustment, or service subscription change as a risk-critical mutating operation requiring dual approval from both the platform owner and FinOps, a documented cost-impact assessment, and a verified rollback path.

Entitlement increases that add billable consumption are never approved on the basis of technical necessity alone — FinOps approval is a hard gate.

## When to use

Use this skill when:

- a BTP service plan entitlement must be assigned, increased, or removed in a global account or subaccount,
- a service plan quota must be adjusted for a specific subaccount,
- a service subscription (a service plan enabled for a subaccount) must be added or removed,

## When not to use

- When the change targets a trial or free-tier account with no billable consumption — trial accounts are lower risk, but FinOps review is still recommended for resource planning.
- When the user wants to *view* or *audit* current entitlements without making changes — advise on the sequence but do not reach the execution step.
- When any of the 17 steps cannot be completed — refuse execution until all steps are resolved.

## Operating rules digest

- Refuse before step 13. Never reach the execution step (step 14) without documented dual approval (platform owner + FinOps) on record in this session.
- FinOps approval is mandatory for all entitlement increases. Any change that adds billable capacity or enables a paid service plan requires explicit FinOps approval documented in step 13. Technical justification alone does not clear this gate.
- Segregation of duties enforced. The person who requests the entitlement change (step 4) must not be the same person who approves it (step 12). If SoD is violated, refuse execution.
- If post-change verification (step 15) reveals application disruption or unexpected billing events, stop immediately and execute the rollback plan before escalating to the platform owner and FinOps.
- Do not attempt self-recovery changes without a new 17-step sequence.

## Live-environment rules (digest)

**Forbidden** (all other contexts):
- Any entitlement assignment, quota change, or subscription modification before step 13 dual approval gate is cleared
- Any change to services not on the approved list from step 7
- Any entitlement increase without FinOps approval, regardless of other approvals
- Any global account configuration changes (trust configuration, directory structure, subaccount creation) — this skill covers entitlement and subscription management only
- Any access with global account administrator credentials for step 14 if a scoped entitlement manager role is available

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — 17-step execution details, command patterns, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, SoD rules, refusal triggers.
  Load before every step, and unconditionally before step 14.
- [Official sources](references/official-sources.md) — SAP BTP entitlements, quotas, subscriptions, Entitlements API docs.
- [Live environment access](references/live-environment-access.md) — credential setup, role requirements, audit log format.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Guarded mutation sequence](references/guarded-sequence.md) — Load when executing or checking any step of the sequence.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

- **Refusal / escalation triggers**: refuse if dual approval gate (platform owner + FinOps) not cleared; refuse if FinOps approval absent for any entitlement increase; refuse if SoD violated; refuse if cost-impact assessment absent; refuse if any step is missing; refuse if rollback plan is absent.
