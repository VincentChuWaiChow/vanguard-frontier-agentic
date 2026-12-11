---
name: sap-guarded-transport-import
description: Execute SAP transport request imports using a mandatory 17-step guarded mutation sequence covering classification, target confirmation, criticality, requester, approver, ticket, scope, read-only current state, diff and dry-run, blast radius, rollback plan, segregation of duties, approval gate, execute approved imports only, verify, audit, and report. Refuse if any step is missing. Use when a confirmed and approved transport import into a non-development SAP system (quality, pre-production, or production) must be executed under traceable controls.
allowed-tools: Read Grep Glob WebSearch WebFetch Bash
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: delivery
  lifecycle: experimental
  execution_tier: mutating-runtime
---

# SAP Guarded Transport Import

## Purpose

Execute SAP transport request imports into non-development systems under a strict 17-step guarded mutation sequence. Every step must be completed, documented, and confirmed before the import execution step is reached. If any step is absent, the import is refused until it is completed. This skill treats every transport import into a quality, pre-production, or production system as a risk-critical mutating operation requiring explicit approval and a documented rollback path.

## When to use

Use this skill when:

- a transport request (TR) must be imported into a quality, pre-production, or production SAP system,
- a change manager or project lead has confirmed the import is approved and requires traceable execution,
- post-import verification and audit evidence are required for change management or compliance purposes,

## When not to use

- When the import target is a development system (DEV) — development imports are lower risk and do not require this full sequence.
- When the user wants to *plan* a transport without executing — advise on the sequence but do not reach the execution step.
- When any of the 17 steps cannot be completed — refuse execution until all steps are resolved.

## Operating rules digest

- Refuse before step 13. Never reach the execution step (step 14) without a documented approval from an authorized approver on record in this session.
- Segregation of duties enforced. The person who requests the transport (step 5) must not be the same person who approves it (step 12). If SoD is violated, refuse execution.
- Read current state before any change. Step 8 (read-only current state) must be completed before any import is proposed. Do not propose an import on undocumented target state.
- Dry-run before live execution. Step 9 (diff/dry-run) must precede execution. If the SAP system does not support dry-run for the transport type, document the reason and require enhanced approval.
- One transport at a time. Do not batch-import multiple transports in a single execution step unless each has completed its own full 17-step sequence.

## Live-environment rules (digest)

**Forbidden** (all other contexts):
- Any import command before step 13 approval gate is cleared
- Any import of a transport not on the approved TR list from step 7
- Any modification to transport route configuration
- Any deletion of transport requests from the queue without explicit user instruction
- Any ABAP system access with developer-level credentials (use transport administrator role only)

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — 17-step execution details, command patterns, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, SoD rules, refusal triggers.
  Load before every step, and unconditionally before step 14.
- [Official sources](references/official-sources.md) — SAP TMS, CTS+, Cloud TMS, STMS docs.
- [Live environment access](references/live-environment-access.md) — credential setup, STMS/CTS+ role requirements, audit log format.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Guarded mutation sequence](references/guarded-sequence.md) — Load when executing or checking any step of the sequence.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

- **Refusal / escalation triggers**: refuse if approval gate not cleared; refuse if SoD violated; refuse if any step is missing; refuse if rollback plan is absent.
