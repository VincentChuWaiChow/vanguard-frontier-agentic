---
name: sap-live-readonly-identity-trust-discovery
description: Inspect SAP Cloud Identity Services (IAS/IPS), BTP trust and federation configuration, XSUAA role collections, and identity provider settings using read-only list, get, describe, and export operations only. Use when read-only discovery of IAS application assignments, IPS connector configuration, XSUAA role collection assignments, corporate identity provider federation, or BTP trust configurations is needed as evidence for advisory, audit, or compliance purposes. Requires pre-authorized read-only credentials. Never creates, updates, deletes, assigns, rotates, modifies trust, or triggers any mutation.
allowed-tools: Read Grep Glob WebSearch WebFetch Bash
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: security
  lifecycle: experimental
  execution_tier: read-only-runtime
---

# SAP Live Read-Only Identity and Trust Discovery

## Purpose

Enumerate SAP Cloud Identity Services (IAS and IPS), BTP trust and federation configuration, XSUAA role collections, and identity provider settings using strictly read-only operations to produce structured evidence for advisory, audit, compliance, or security review purposes. Every action taken by this skill must appear on the allowed-actions list below. This skill never changes state, never modifies trust configuration, and never assigns or revokes any identity or role.

## When to use

Use this skill when the user needs to:

- list IAS applications and their assigned identity providers, risk-based authentication policies, and MFA enforcement settings,
- enumerate IPS connectors (source and target systems), transformation scripts, and provisioning job history in read-only mode,

## When not to use

- When any creation, update, deletion, assignment, rotation, trust modification, or trigger is needed — use the appropriate mutating skill or escalate to an authorized administrator.
- When no live access has been authorized by the user — operate in advisory mode only and state that no live evidence was gathered.
- When the user has not confirmed credential scope is read-only — refuse until confirmed.
- When the request is about GRC Access Control ruleset review or SoD conflict classification without live enumeration — use `sap-security-iam-grc-sod-review`.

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
- [Official sources](references/official-sources.md) — SAP IAS, IPS, XSUAA, BTP trust documentation.
- [Live environment access](references/live-environment-access.md) — credential setup, role requirements, audit log format, redaction rules.
- [Operating rules](references/operating-rules.md) — Load when classifying findings or planning any live command.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Refusal / escalation triggers**: refuse if any requested action is on the forbidden list; escalate to the appropriate skill or an authorized administrator.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
