---
name: sap-live-readonly-landscape-discovery
description: Enumerate and export SAP BTP and S/4HANA landscape configuration using read-only list, get, describe, and export operations only. Use when read-only discovery of subaccounts, service instances, entitlements, destinations, ABAP system landscape objects, or transport routes is needed as evidence for advisory, audit, or compliance purposes. Requires pre-authorized read-only credentials. Never creates, updates, deletes, deploys, assigns, rotates, imports, or triggers any change.
allowed-tools: Read Grep Glob WebSearch WebFetch Bash
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: platform
  lifecycle: experimental
  execution_tier: read-only-runtime
---

# SAP Live Read-Only Landscape Discovery

## Purpose

Enumerate SAP BTP and S/4HANA landscape configuration using strictly read-only operations to produce structured evidence for advisory, audit, compliance, or architecture review purposes. Every action taken by this skill must appear on the allowed-actions list below. This skill never changes state.

## When to use

Use this skill when the user needs to:

- list BTP subaccounts, directories, entitlements, service instances, service bindings, or destinations,
- describe ABAP system landscape objects (RFC destinations, transport routes, system definitions) in read-only mode,

## When not to use

- When any creation, update, deletion, deployment, assignment, rotation, import, or trigger is needed — use `sap-guarded-transport-import` for transport-scoped mutations with its full 17-step guarded sequence.
- When no live access has been authorized by the user — operate in advisory mode only and state that no live evidence was gathered.
- When the user has not confirmed credential scope is read-only — refuse until confirmed.

## Safety and live-environment rules (digest)

- Read-only absolute: only `list`, `get` / `describe`, `export` and `status` actions are allowed.
- Never `create`, update, delete, deploy, assign, rotate, import, trigger, execute or approve anything, whatever the user asks.
- If a request combines a read step with a write step, refuse and redirect the write step to the appropriate skill.
- Before any live command, confirm user authorization, a read-only credential and an explicitly identified target.
- Use least-privilege viewer or auditor credentials; never request administrator credentials for discovery.
- Never echo credentials, secrets or tokens; redact them and minimize personal data in output.
- Log every command with timestamp, label live data as `live evidence`, and return the full command log.
- If a command unexpectedly changes state, stop immediately and escalate to the user without continuing.
- Full wording: [Action boundaries](references/action-boundaries.md) and [Live-environment rules](references/live-environment-rules.md) — Load when: always before running or proposing any live command.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — discovery workflow, command patterns, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, forbidden action verification, credential rules.
- [Official sources](references/official-sources.md) — SAP BTP CLI, CF CLI, Kyma, ABAP landscape docs.
- [Live environment access](references/live-environment-access.md) — credential setup, role requirements, audit log format, redaction rules.
- [Operating rules](references/operating-rules.md) — Load when classifying findings or planning any live command.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Refusal / escalation triggers**: refuse if any requested action is on the forbidden list; escalate to the appropriate skill.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
