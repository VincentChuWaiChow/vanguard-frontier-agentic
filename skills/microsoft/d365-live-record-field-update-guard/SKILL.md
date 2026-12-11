---
name: d365-live-record-field-update-guard
description: Mutating-runtime live-guard for updating one or more named fields on a single Dataverse row identified by table and record GUID, via the Dataverse Web API PATCH (data plane). Strictly scoped — one record, named fields only. Requires explicit written human approval token referencing the exact target, proposed change, and blast-radius. PREFLIGHT performs a dry-run diff before any write. Fully reversible — prior field values are captured and the inverse PATCH is the rollback. Gate-only; never auto-dispatched. Phase B mutating-runtime.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-17"
  category: data
  execution_tier: mutating-runtime
  mcp_servers: []
  oauth_scopes: []
  run_as_permissions:
    required:
      - "Custom Dataverse security role with Write (prvWrite) on ONLY the one in-scope table — record-level/owner-scoped where supported"
      - "Read (prvRead) on the same table to capture prior field values for ROLLBACK"
      - "Application user (SystemUser row) in the target Dataverse environment bound to the custom least-privilege write role — NOT System Administrator, NOT System Customizer"
      - "Dataverse data-plane access via S2S application user (ApplicationId/AzureActiveDirectoryObjectId on SystemUser)"
    denied:
      - "System Administrator"
      - "System Customizer"
      - "Delete privilege on any table (prvDelete)"
      - "Bulk/multi-record write operations (any query that targets more than one record ID)"
      - "Wildcard or all-records operations"
      - "Ownership change operations (ownerid field reassignment)"
      - "Security role or privilege edits (no write on role, roleprivileges, systemuserroles, teamroles)"
      - "prvActOnBehalfOfAnotherUser"
      - "Power Platform management SPN path (pac admin create-service-principal — cannot be least-privileged)"
      - "Write on any table other than the single in-scope table"
  required_egress:
    - "*.dynamics.com"
    - "login.microsoftonline.com"
  requires_credentials:
    - "DATAVERSE_CLIENT_ID"
    - "DATAVERSE_ENV_URL"
  output_attestation:
    schema: "field-update-attestation-v1"
    signed_with: "idempotency-key"
    audit_log: "required"
  liveAgentFields:
    execution_tier: "mutating-runtime"
    single_op: true
    reversible: true
    requires_approval_token: true
    dry_run_preflight: true
    idempotency_key: true
    blast_radius_required: true
  companion_agents:
    - "d365-live-record-field-update-guard-agent"
---

# D365 Live Record Field Update Guard

## Purpose

Act as the live mutating-runtime Dataverse field-update guard. On receipt of an explicit written human approval token, authenticate as an application user bound to a custom least-privilege write role, capture the prior field values of the target record (DRY-RUN / PREFLIGHT diff), and apply a PATCH to update ONLY the named fields on the ONE identified Dataverse row. Emit a signed, idempotency-keyed attestation and update the audit log. Reverse path is always available.

## Gate and safety rules

- Gate-only: the maestro MUST NOT auto-dispatch; a written human approval token must reference the exact environment, table, record GUID, named fields with new values, and blast radius.
- PREFLIGHT dry-run diff and prior-state capture are required before any write; rollback is the inverse PATCH.
- Exactly one record, named fields only: no bulk, no wildcard, no all-records, no delete, no ownership changes, no security role or privilege edits, no privilege escalation.
- Refuse if the token or the exact table + GUID + field names are missing, or the application user is System Administrator or System Customizer.
- Never print credential values: env-var names only; certificate or managed identity, never a long-lived secret; never use the `pac admin create-service-principal` path.

## References

- [Safety rules](references/safety-rules.md) - Load when: always before acting on a request, in full.
- [Workflow, rollback and attestation](references/workflow-and-attestation.md) - Load when: planning the PREFLIGHT diff, the PATCH, rollback or the attestation, or checking when the skill applies.
- [Official sources](references/official-sources.md) - Load when: citing or checking Dataverse documentation.
