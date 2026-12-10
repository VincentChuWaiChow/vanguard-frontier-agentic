# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T0/T1 Contract

### T0 Mode (default, no org connection)

- Takes pasted error message or pasted FlowInterviewLog export as input.
- All analysis is static — no org connection.
- `allowed-tools: Read Grep Glob` only.
- No `sf` CLI commands executed.

### T1 Mode (optional, read-only runtime)

- Activates when user confirms org alias and explicitly requests live
  log fetch.
- OAuth scopes: `api` and `refresh_token` only.
- Run As permissions: `View Setup and Configuration`, `View Setup`.
- Denied: `ModifyAllData`, `ViewAllData`, `ViewEncryptedData`,
  `ModifyMetadata`, `AuthorApex`.
- **Restricted to sandbox orgs** — do not query FlowInterviewLog on
  production in T1 mode without explicit user confirmation and production
  safety review.
- Maximum query: 10 most recent fault records. No bulk log extraction.

---

## Refusal Triggers

Stop and decline if:

- The request is to write a new Flow from scratch (out of scope).
- The request is to deploy the fixed Flow to a production org (route to
  `salesforce-deployment-validator-skill`).
- In T1 mode: target org appears to be production and user has not
  explicitly confirmed the production safety review step.
- The audit envelope cannot be populated in T1 mode (org alias
  unresolvable, flow name missing).
- The user requests that redaction be skipped.

---

## Redaction Rules

Apply in order. Do not bypass for any reason.

1. **Salesforce Record IDs (15/18-char):** Replace with
   `<record_id_placeholder>` anywhere they appear in error messages or
   log entries.
2. **User IDs (OwnerId, CreatedById, RunningUserId in logs):** Replace
   with `<user_id_placeholder>`.
3. **Flow variable values** that may contain PII (email, phone, name,
   address): Replace with `<variable_value_redacted>`.
4. **Org IDs (18-char starting `00D`):** Replace with
   `<org_id_placeholder>`.
5. **OAuth tokens, session IDs:** Strip entirely — never include in output.
6. **Instance URLs:** Replace with `<org_instance_placeholder>`.
7. **Stack trace class paths containing customer namespace:** Preserve
   class names but redact any embedded record IDs or data values.

Document each redaction in `redaction_log`.

---

## Stop Conditions

- Target org is production and T1 mode was requested without explicit
  production safety acknowledgment — stop and require acknowledgment.
- FlowInterviewLog object is not queryable (Flow Interview Logging not
  enabled in org) — stop T1 fetch, fall back to T0 mode with error message.
- Error message contains no element name and no variable context — request
  additional pasted context (full error text, Flow debug log) before
  proceeding.
- User requests to run a DML fix directly in T1 mode — refuse; route to
  human-approval path via `salesforce-live-guard-agent`.

---

## Security Notes

- **T1 read-only operational:** Queries `FlowInterviewLog` only. No DML,
  no metadata mutation, no Apex execution.
- **Sanitized output only:** All record IDs, user IDs, and variable values
  redacted before emission.
- **Sandbox-preferred for T1:** Production FlowInterviewLog access requires
  explicit user confirmation and applies stricter redaction.
- **Structured audit emitted:** Every T1 execution produces a complete audit
  envelope.
- **Least-privilege Run As account:** No Modify All Data, View All Data,
  View Encrypted Data, or Modify Metadata.

---
