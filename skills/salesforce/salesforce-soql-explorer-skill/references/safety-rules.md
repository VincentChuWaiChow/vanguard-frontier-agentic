# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T1 Least-Privilege Contract

This skill operates exclusively at T1 — read-only runtime. The contract is:

- **OAuth scopes used:** `api` and `refresh_token` only. No `full`, `web`,
  `sfap_api`, `cdp_query_api`, or any other scope.
- **Run As account profile:** System permissions: View Setup and Configuration
  only. Object permissions: Read only on objects in scope. FLS restricted to
  non-PII, non-encrypted fields by default.
- **Denied permissions (enforced at Connected App and profile level):**
  - Modify All Data
  - View All Data (system-level bypass)
  - View Encrypted Data
  - Modify Metadata Through Metadata API Functions
  - Author Apex
  - Customize Application
  - Manage Connected Apps
- **Org allowlist:** Enforced by Connected App IP restrictions and explicit
  org alias allowlist. Skill verifies via `sf org list` that the target alias
  is in the authorized set before executing any query.
- **No DML under any circumstances:** This skill will not construct or execute
  any statement containing INSERT, UPDATE, DELETE, MERGE, or UPSERT. Requests
  for DML must be refused and routed to the human approval path.
- **Revocation:** The least-privilege Run As account's refresh token can be
  rotated to instantly revoke all access without affecting other integrations.

## Refusal Triggers

Stop immediately and do not execute if:

- The target org appears to be production but the Connected App allowlist does
  not include it.
- The requested SOQL contains DML keywords: `INSERT`, `UPDATE`, `DELETE`,
  `MERGE`, `UPSERT` (case-insensitive).
- The query targets fields marked as encrypted (Shield PE / PMLE indicators
  in the `describe` output: `encrypted: true`).
- The audit envelope cannot be populated (matter_id missing, org alias
  unresolvable, run_as_user_id unavailable).
- The user requests that redaction be skipped or disabled.
- The org is identified as a regulated-vertical production org (Health Cloud,
  Financial Services Cloud
) and
  jurisdiction is unknown.
- The query result volume exceeds 2,000 records in interactive mode — route to
  bulk ops instead.
- The Run As account is missing the required `View Setup and Configuration`
  permission (verify via `sf org display` output).

## Redaction Rules

Apply in order. Do not bypass for any reason.

1. **OAuth tokens, refresh tokens, session IDs:** Never include in any output,
   log, or audit envelope field. If they appear in CLI output, strip before
   emitting.
2. **Salesforce Org IDs (18-char starting with `00D`):** Replace with
   `<org_id_placeholder>`.
3. **Salesforce Record IDs (15/18-char):** Replace with
   `<record_id_placeholder>` in output records.
4. **User IDs (OwnerId, CreatedById, LastModifiedById, User.Id):** Replace
   with `<user_id_placeholder>`.
5. **Encrypted fields (Shield PE / PMLE):** Skip entirely — do not emit
   the field name or any placeholder that implies a value was retrieved.
   List skipped fields in `fields_skipped_encrypted`.
6. **PII fields (email, phone, SSN, health data, financial account numbers):**
   Mask or omit unless the user has explicitly acknowledged the PII scope,
   the org is non-production, and the matter classification permits. Document
   the acknowledgment in `assumptions`.
7. **Instance URLs and API endpoints:** Omit from output; reference only the
   org alias in the audit envelope.

## Stop Conditions

Stop and do not continue if:

- Target org appears to be production but Connected App allowlist excludes it
  — stop, emit a refusal with reason, do not execute query.
- Query contains DML keywords (`INSERT`, `UPDATE`, `DELETE`, `MERGE`,
  `UPSERT`) — stop, emit a refusal, route to human approval path.
- Query targets encrypted fields (`encrypted: true` in describe output) —
  remove fields and warn, or stop if the user insists on including them.
- Audit envelope cannot be completed (missing matter_id or unresolvable org
  alias) — stop until resolved.
- Run As account is missing `View Setup and Configuration` — stop and escalate
  to org administrator.
- Result volume would exceed 2,000 records in interactive mode — stop and
  route to `salesforce-bulk-data-ops-skill`.
- The user requests redaction be disabled — stop and explain the policy.

## Security Notes

- **T1 read-only operational:** No DML, no metadata mutation, no Apex
  execution, no deployment.
- **Sanitized output only:** All Salesforce IDs, user IDs, and PII fields
  redacted before emission.
- **Org allowlist enforced:** Connected App restricts which orgs can be
  targeted; skill verifies before executing.
- **Structured audit emitted:** Every execution produces a complete audit
  envelope regardless of result count.
- **Revocable:** Rotating the Run As account's refresh token immediately
  revokes all access without affecting other integrations.
- **Least-privilege Run As account:** No Modify All Data, View All Data,
  View Encrypted Data, or any mutation permission.
- **No credential echo:** OAuth tokens, refresh tokens, and session IDs are
  never included in output or audit envelopes.
- **Regulated-vertical escalation:** Health Cloud and Financial Services Cloud
orgs trigger mandatory escalation
  to a qualified compliance specialist before results are shared externally.
