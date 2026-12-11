# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T1 Least-Privilege Contract

This skill operates at T1 — read-only runtime.

- **OAuth scopes:** `api` and `refresh_token` only.
- **Run As account permissions:**
  - REQUIRED: `View Setup and Configuration`
  - DENIED: `ModifyAllData`, `ViewAllData`, `ViewEncryptedData`, `ModifyMetadata`,
    `AuthorApex`, `ManageConnectedApps`
- **No View All Data:** Unlike the test runner skill, this skill does NOT require
  `View All Data`. Log retrieval uses `sf apex get log` which operates under the
  `View Setup and Configuration` permission scope.
- **Read-only:** Retrieves log content only. No code execution, no DML, no metadata change.
- **Log content sensitivity:** Debug logs may contain field values from records processed
  during the transaction. Apply PII redaction rules strictly.

## Redaction Rules

Apply in order before emitting any output. Never bypass for any reason.

1. **OAuth tokens, refresh tokens, session IDs:** Never include. Strip from any CLI output.
2. **Salesforce Org IDs (18-char starting with `00D`):** Replace with `<org_id_placeholder>`.
3. **Salesforce Record IDs (15/18-char alphanumeric):** Replace with `<record_id_placeholder>`
   in all log excerpts. Record IDs appear frequently in `USER_DEBUG`, `DML_BEGIN`, and
   `SOQL_EXECUTE_BEGIN` lines.
4. **User IDs (OwnerId, CreatedById, Running User ID, User.Id):** Replace with `<user_id_placeholder>`.
5. **Email addresses in log output:** Replace with `<email_placeholder>` unless the user
   explicitly acknowledges PII scope and the org is non-production.
6. **Phone numbers, SSNs, financial account numbers in log output:** Replace with
   `<pii_placeholder>`. Flag in `redactions_applied`.
7. **Session tokens and access tokens in USER_DEBUG lines:** Strip entirely. Do not include
   a placeholder that implies a token value was present.
8. **Instance URLs:** Replace with org alias in output. Do not emit raw instance URLs.
9. **Stack traces:** Retain class names and line numbers — required for diagnosis. Replace
   any record IDs embedded in exception messages.

## Stop Conditions

Stop and do not continue if:

- Log retrieval fails and the user cannot provide log content directly — stop and explain
  that a log ID, user context, or pasted log content is required.
- Log content contains fields identified as encrypted (Shield PE / PMLE) — skip those
  entries, note the redaction, and analyze the remainder.
- The audit envelope cannot be completed — stop until matter_id or org alias is resolved.
- The user requests redaction to be disabled — stop and explain the policy.
- Log content is from a production org and contains PII fields — apply maximum redaction;
  if PII is pervasive and the matter classification does not permit, stop and escalate to
  the compliance specialist.


## Security Notes

- **T1 read-only runtime:** No code execution, no DML, no metadata mutation.
- **No View All Data required:** Log retrieval operates under `View Setup and Configuration`
  only. This distinguishes this skill from the test runner and reduces its permission footprint.
- **Log content sensitivity:** Apex debug logs may capture field values, user data, and API
  payloads. PII and encrypted field redaction is mandatory.
- **Sanitized output only:** All record IDs, user IDs, session tokens, and PII values
  redacted before emission. Raw log lines are never echoed.
- **Structured audit:** Every execution produces a complete audit envelope including
  `pii_risk_assessed` and `redactions_applied` fields.
- **Revocable:** Rotating the Run As account's refresh token immediately revokes all access.
