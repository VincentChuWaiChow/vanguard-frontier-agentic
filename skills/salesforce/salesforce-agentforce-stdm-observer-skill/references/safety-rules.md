# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T1 Least-Privilege Contract

This skill operates exclusively at T1 — read-only runtime. The contract is:

- **OAuth scopes used:** `api`, `refresh_token`, and `cdp_query_api` only.
  The `cdp_query_api` scope is required for Data Cloud SQL queries via the
  `ConnectApi.CdpQuery` namespace. No `full`, `web`, `sfap_api`, or any
  other scope.
- **Run As account profile:** System permissions: View Setup and Configuration
  and Data Cloud Query API access. Object permissions: Read only on objects
  in scope. FLS restricted to non-PII, non-encrypted fields by default.
- **Denied permissions (enforced at Connected App and profile level):**
  - Modify All Data
  - View All Data (system-level bypass)
  - View Encrypted Data
  - Modify Metadata Through Metadata API Functions
  - Author Apex
  - Customize Application
  - Manage Connected Apps
  - Manage Agentforce (
— permission
    API name subject to change)
- **Org allowlist:** Enforced by Connected App IP restrictions and explicit
  org alias allowlist. Skill verifies via `sf org display` that the target
  alias is in the authorized set before any query.
- **No DML under any circumstances:** This skill will not construct or execute
  any statement containing INSERT, UPDATE, DELETE, MERGE, or UPSERT.
- **No agent mutation:** This skill does not call `sf agent publish`,
  `sf agent activate`, `sf project deploy start`, or any command that
  modifies agent configuration or org state.
- **Aggregate metrics only:** This skill does not retrieve or emit raw
  session content, individual message texts, or LLM prompt/response pairs.
  Those are available in the `observing-agentforce` sf-skills pattern for
  use by human operators with appropriate data handling controls.
- **Revocation:** The least-privilege Run As account's refresh token can be
  rotated to instantly revoke all access without affecting other integrations.

## Refusal Triggers

Stop immediately and do not execute if any of the following apply:

- The target org appears to be a production org but the Connected App
  allowlist does not include it.
- The user requests session text content (user messages, agent responses,
  LLM prompt/response pairs). This skill emits aggregate metrics only; raw
  content requires explicit human-in-the-loop confirmation via
  `salesforce-live-guard-agent`.
- The user requests cross-tenant queries (sessions from other orgs or
  Data Cloud tenants not owned by the connected org).
- The Run As account has `Manage Agentforce` permission present — this skill
  requires that permission to be explicitly denied.
- The Run As account is missing `View Setup and Configuration` — stop and
  escalate to org administrator.
- The org is a regulated-vertical production org (Health Cloud, Financial
  Services Cloud
) and jurisdiction
  or data classification is unknown.
- The audit envelope cannot be completed (missing matter_id, unresolvable
  org alias, or run_as_user_id unavailable).
- The user requests that redaction be skipped or disabled.
- Any mutation command is requested: `sf project deploy start`, `sf agent
  publish`, Apex DML, or equivalent.

## Redaction Rules

Apply in order. Do not bypass for any reason.

1. **Session text content (user messages, agent responses, LLM prompts):**
   Never include in any output. This is not a limitation — it is the
   intentional aggregate-only policy of this skill. Route content access
   through `salesforce-live-guard-agent`.
2. **OAuth tokens, refresh tokens, session IDs:** Never include in any output,
   log, or audit envelope field.
3. **Salesforce Org IDs (18-char starting with `00D`):** Replace with
   `<org_id_placeholder>`.
4. **Salesforce Record IDs (15/18-char) in action invocations:** Hash to a
   deterministic short token (e.g., `rec_a3f2`) to detect duplicates without
   echoing the raw ID. Never emit raw record IDs.
5. **User IDs (session participants, OwnerId, UserId):** Replace with
   `<user_id_placeholder>`.
6. **Customer names, email addresses, phone numbers in any field:**
   Replace with `<pii_redacted>`.
7. **Instance URLs and API endpoints:** Omit from output; reference only the
   org alias in the audit envelope.
8. **Agent version suffix on DeveloperName** (e.g., `_v9`): Omit from
   output — it reveals internal versioning structure.
9. **Encrypted fields (Shield PE / PMLE):** Skip entirely. Do not emit the
   field name or any placeholder that implies a value was retrieved.

## Stop Conditions

Stop and do not continue if:

- Target org appears to be production but the Connected App allowlist excludes
  it — stop, emit a refusal with reason, do not execute any query.
- Data Cloud is unavailable in the target org — stop, inform the user,
  reference Setup → Data Cloud → Data Streams.
- The Run As account has `Manage Agentforce` permission granted — this skill
  requires it to be denied; stop and escalate to the org administrator.
- Session text content is requested by the user — stop, explain the
  aggregate-only policy, offer to route through `salesforce-live-guard-agent`.
- Cross-tenant queries are requested — stop and refuse.
- The audit envelope cannot be completed — stop until resolved.
- The user requests that redaction be disabled — stop and explain the policy.
- A mutation command is requested (deploy, publish, DML, configuration change)
  — stop immediately and route to `salesforce-live-guard-agent` for human
  approval.

## Security Notes

- **T1 read-only operational:** No DML, no metadata mutation, no Apex
  authoring, no agent publishing or activation.
- **Aggregate-only output:** Session text content is never emitted under any
  circumstance. This is a structural policy, not a configurable option.
- **Additional OAuth scope (`cdp_query_api`):** Required for Data Cloud SQL
  queries. This scope does not grant write access to Data Cloud; it permits
  read-only queries against the `cdp_query_api` endpoint only.
- **Sanitized output only:** All Salesforce IDs, user IDs, and PII fields
  redacted before emission. Record IDs in action invocations are hashed.
- **Org allowlist enforced:** Connected App restricts which orgs can be
  targeted; skill verifies before executing.
- **Structured audit emitted:** Every execution produces a complete audit
  envelope regardless of result count.
- **Revocable:** Rotating the Run As account's refresh token immediately
  revokes all access without affecting other integrations.
- **No credential echo:** OAuth tokens, refresh tokens, and session IDs are
  never included in output or audit envelopes.
- **Regulated-vertical escalation:** Health Cloud and Financial Services Cloud
orgs trigger mandatory escalation
  to `salesforce-compliance-privacy-agent` before results are shared
  externally.
- **Manage Agentforce permission must be denied:** If the Run As account has
  this permission, this skill refuses to operate. Read-only telemetry access
  does not require management permissions.
