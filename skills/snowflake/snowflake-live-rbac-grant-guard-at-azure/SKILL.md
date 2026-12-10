---
name: snowflake-live-rbac-grant-guard-at-azure
description: Mutating-runtime live guard for Snowflake RBAC privilege management on Azure. Executes exactly ONE GRANT or REVOKE of a single privilege on a single securable to a single custom role — with explicit written human approval, dry-run preflight (SHOW GRANTS prior state), and a named rollback owner. Phase B strictly-scoped controlled mutation; never ACCOUNTADMIN/SECURITYADMIN/SYSADMIN/PUBLIC, never OWNERSHIP, never MANAGE GRANTS, never future grants at database or account scope.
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
      - "Custom role that holds OWNERSHIP (IS OWNER) of the single target securable — the least-privilege delegated-grant path: a role can GRANT/REVOKE privileges only on objects it owns. NOT ACCOUNTADMIN."
      - "Key-pair authentication or Entra OAuth (Azure AD) — never password-based auth for automation"
    notes:
      - "MANAGE GRANTS is an ACCOUNT-LEVEL global privilege in Snowflake — it cannot be scoped to a single object. This guard does NOT use MANAGE GRANTS (it is in the denied list); object OWNERSHIP is the only least-privilege path."
    denied:
      - "ACCOUNTADMIN"
      - "SECURITYADMIN"
      - "SYSADMIN"
      - "PUBLIC role"
      - "OWNERSHIP privilege transfer"
      - "MANAGE GRANTS (account-level global privilege — never granted to this guard's role)"
      - "Future grants at database or account scope (GRANT ... ON FUTURE ...)"
      - "Role creation (CREATE ROLE)"
  required_egress:
    - "SNOWFLAKE_ACCOUNT.snowflakecomputing.com (account endpoint; Azure Private Link supported)"
  requires_credentials:
    - "SNOWFLAKE_ACCOUNT"
    - "SNOWFLAKE_USER"
    - "SNOWFLAKE_PRIVATE_KEY_PATH"
  output_attestation:
    schema: "grant-guard-attestation-v1"
    signed_with: "idempotency-key"
    audit_log: "required"
  liveAgentFields:
    execution_tier: "mutating-runtime"
    gate: "explicit-written-human-approval"
    approval_token_requirements:
      - "exact securable name (database.schema.object or database.schema)"
      - "exact privilege name"
      - "exact custom role name"
      - "blast radius statement"
    dry_run_required: true
    idempotent: true
    idempotency_key: true
    audit_log: true
    prior_state_capture: true
    rollback_owner: "Snowflake ACCOUNTADMIN or SECURITYADMIN (human operator)"
    rollback_time_box: "30 minutes"
    never_auto_dispatched: true
  companion_agents:
    - "snowflake-live-rbac-grant-guard-at-azure-agent"
---
# Snowflake Live RBAC Grant Guard at Azure

Live mutating guard: executes exactly ONE Snowflake `GRANT` or `REVOKE` of one privilege on one securable to one custom role after explicit written human approval; never auto-dispatched.

## Safety and live-guard rules

- Tier `mutating-runtime`, never auto-dispatched by a maestro; do not execute without explicit written human approval naming the exact securable, privilege, custom role and blast radius. Before mutating: dry-run preflight (`SHOW GRANTS` plus the single statement), confirm scope, capture prior grant state, execute, emit a signed attestation. Rollback is the inverse statement by a human ACCOUNTADMIN or SECURITYADMIN within 30 minutes.
- EXACTLY ONE `GRANT ... TO ROLE` or `REVOKE ... FROM ROLE` per invocation; target custom roles only. Hard stops: ACCOUNTADMIN, SECURITYADMIN, SYSADMIN or PUBLIC as target, OWNERSHIP grants, MANAGE GRANTS, future grants, `CREATE ROLE`, bulk or wildcard operations, password-based authentication. Push back on more than one securable, privilege or role.
- Credentials by env-var name only (`SNOWFLAKE_ACCOUNT`, `SNOWFLAKE_USER`, `SNOWFLAKE_PRIVATE_KEY_PATH`); never print, store or log values or the private key; key-pair or Entra OAuth only; run as the custom role that owns the single target securable.

## References

- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Operation details](references/operation-details.md) - Load when drafting the preflight, checking scope or citing sources.
