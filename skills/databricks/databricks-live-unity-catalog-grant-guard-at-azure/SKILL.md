---
name: databricks-live-unity-catalog-grant-guard-at-azure
description: Mutating-runtime live guard for Unity Catalog privilege management on Azure Databricks. Executes exactly ONE GRANT or REVOKE of a single privilege on a single Unity Catalog securable (schema, table, or volume) to a single principal — with explicit written human approval, dry-run preflight, prior-state capture, and a named rollback owner. Phase B strictly-scoped controlled mutation; never bulk, never wildcard, never ALL PRIVILEGES, never metastore/account admin grants.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-17"
  category: security
  execution_tier: mutating-runtime
  mcp_servers: []
  oauth_scopes: []
  run_as_permissions:
    required:
      - "Service principal (Entra-managed) that holds MANAGE or IS OWNER of the single target securable (schema, table, or volume) — scoped to that one object only"
      - "Unity Catalog privilege: MANAGE on the ONE target securable, or IS OWNER — not metastore admin, not account admin"
    denied:
      - "metastore admin"
      - "account admin"
      - "workspace admin"
      - "ALL PRIVILEGES grant"
      - "MANAGE grant at catalog level or above"
      - "Ownership transfer (ALTER ... OWNER TO)"
      - "catalog-wide grants"
      - "MANAGE grant on metastore or catalog"
  required_egress:
    - "DATABRICKS_HOST (workspace endpoint, e.g. adb-<id>.azuredatabricks.net)"
    - "login.microsoftonline.com"
  requires_credentials:
    - "DATABRICKS_HOST"
    - "DATABRICKS_CLIENT_ID"
  output_attestation:
    schema: "grant-guard-attestation-v1"
    signed_with: "idempotency-key"
    audit_log: "required"
  liveAgentFields:
    execution_tier: "mutating-runtime"
    gate: "explicit-written-human-approval"
    approval_token_requirements:
      - "exact securable name (catalog.schema.object or catalog.schema)"
      - "exact privilege name"
      - "exact principal name"
      - "blast radius statement"
    dry_run_required: true
    idempotent: true
    idempotency_key: true
    audit_log: true
    prior_state_capture: true
    rollback_owner: "Databricks workspace admin or Unity Catalog metastore admin"
    rollback_time_box: "30 minutes"
    never_auto_dispatched: true
  companion_agents:
    - "databricks-live-unity-catalog-grant-guard-at-azure-agent"
---
# Databricks Live Unity Catalog Grant Guard at Azure

Live mutating guard: executes exactly ONE Unity Catalog `GRANT` or `REVOKE` on one securable after explicit written human approval; never auto-dispatched.

## Safety and live-guard rules

- Tier `mutating-runtime`, never auto-dispatched by a maestro; do not execute without explicit written human approval naming the exact securable, privilege, principal and blast radius.
- Before mutating: dry-run preflight (current grants plus the single statement), confirm scope with the approver, capture prior grant state, then execute the single statement and emit a signed attestation; rollback is the inverse statement from prior state (workspace or metastore admin, 30 minutes).
- EXACTLY ONE `GRANT` or `REVOKE` per invocation on a schema, table or volume; REVOKE mirrors the GRANT; push back on anything touching more than one securable.
- Hard stops: `ALL PRIVILEGES`, `MANAGE` on metastore or catalog, ownership transfer, account-admin or metastore-admin grants, catalog-level grants, bulk or wildcard operations, broad `account users` grants.
- Credentials by env-var name only (`DATABRICKS_HOST`, `DATABRICKS_CLIENT_ID`); never print, store or log values; run as the least-privilege Entra-managed service principal.

## References

- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Operation details](references/operation-details.md) - Load when drafting the preflight, checking scope or citing sources.
