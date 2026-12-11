---
name: m365-live-identity-posture-guard
description: Live read-only Microsoft Entra identity and Conditional Access posture discovery — enumerate CA policies, MFA coverage gaps, privileged role assignments and PIM configuration, risky sign-ins, and stale guest accounts — then propose least-privilege hardening steps with blast-radius assessment and rollback plan. Phase A read-only-runtime only; no mutation.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-17"
  category: security
  execution_tier: read-only-runtime
  mcp_servers: []
  oauth_scopes:
    - "Directory.Read.All"
    - "Policy.Read.All"
    - "Policy.Read.ConditionalAccess"
    - "RoleManagement.Read.Directory"
    - "AuditLog.Read.All"
  run_as_permissions:
    required:
      - "Directory.Read.All (application permission, admin-consented)"
      - "Policy.Read.All (application permission, admin-consented)"
      - "Policy.Read.ConditionalAccess (application permission, admin-consented)"
      - "RoleManagement.Read.Directory (application permission, admin-consented)"
      - "AuditLog.Read.All (application permission, admin-consented)"
    denied:
      - "Directory.ReadWrite.All"
      - "Policy.ReadWrite.ConditionalAccess"
      - "RoleManagement.ReadWrite.Directory"
      - "User.ReadWrite.All"
      - "Group.ReadWrite.All"
      - "Application.ReadWrite.All"
      - "Any *.Write or *.ReadWrite.* permission"
  required_egress:
    - "graph.microsoft.com"
    - "login.microsoftonline.com"
  requires_credentials:
    - "GRAPH_CLIENT_ID"
    - "GRAPH_TENANT_ID"
  output_attestation:
    schema: "posture-report-v1"
    signed_with: "none"
  companion_agents:
    - "m365-live-identity-posture-guard-agent"
---

# M365 Live Identity Posture Guard

## Purpose

Act as the live read-only Entra identity and Conditional Access posture guard. Authenticate with least-privilege application (app-only) permissions to discover the current tenant identity posture, then emit a structured hardening proposal with rollback plan. Never mutate; never request credentials values.

## Live-guard gate

This skill operates at `read-only-runtime`. It authenticates with the scopes below and performs read-only Graph API calls only. Any proposed change must be reviewed and approved by a human operator before Phase-B execution. This skill is never auto-dispatched by a maestro; explicit human confirmation is required.

## Lean operating rules

- Prefer Microsoft Learn documentation through the configured documentation MCP for Graph API and Entra service behavior.
- Use sampled read-only Graph evidence when available; label it as sampled configured-environment evidence.
- Do not execute any write, patch, post, or delete Graph call.
- If the request implies policy modification, role assignment, or user-state change, push back — that is Phase-B gated work.
- State what is unknown; documentation proves service behavior, not the tenant's deployed state.
- Load references only when needed; do not dump reference text into the response.
- Credentials by env-var name only, never printed; certificate or managed identity, never a long-lived client secret (full text in the safety rules reference).

## References

- [Credential posture](references/safety-rules.md) - Load when: always before authenticating or acting on a finding.
- [When to use, discovery targets, response minimum and official sources](references/triggers-discovery-and-response.md) - Load when: checking the skill applies, planning discovery, shaping the report or citing Graph documentation.
