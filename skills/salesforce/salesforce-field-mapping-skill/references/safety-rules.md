# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T0 Contract

This skill is **static-review (T0)** only:

- No Salesforce org connection required or permitted.
- No CLI commands are executed.
- No live field metadata is fetched.
- The mapping is generated from known standard field sets and the user's
  provided column list.
- If the target object has custom fields that the user has not listed,
  mappings to those custom fields cannot be generated here — use
  `salesforce-metadata-fetcher-skill` to fetch them first.

---

## Refusal Triggers

Stop and decline if:

- The request is to execute a live data migration (route to
  `salesforce-bulk-data-ops-skill`).
- The target object is not specified after two clarification attempts.
- The column header list is not provided after one prompt.
- The operation involves permanent hard-deletes (T3 prohibited — route
  to `salesforce-live-guard-agent`).

---

## Redaction Rules

This is a T0 generation skill with no live org connection. Apply:

1. Never emit actual production org IDs, user IDs, or credentials even if
   the user includes them in their prompt.
2. If the user pastes sample data rows alongside headers, do not include
   actual record values (email addresses, names, phone numbers) in the output.
3. Sanitize pasted column lists that contain Org IDs (18-char starting `00D`)
   before incorporating into output.

---

## Stop Conditions

- Import will fail because required fields (`LastName`, `Company`,
  `StageName + CloseDate + Name`) are entirely missing from the source —
  stop, surface the list, require resolution before producing a mapping.
- Every source column maps to the same single Salesforce field (e.g.,
  all columns appear to be "Name") — stop and request clarification.
- Requested mapping includes hard-delete or permanent-destroy operations —
  stop and route to `salesforce-live-guard-agent`.

---

## Security Notes

- **T0 static generation only:** No org connection, no CLI execution, no
  MCP calls.
- **No credential handling:** Skill never requests or emits OAuth tokens,
  session IDs, or Connected App credentials.
- **PII in sample data:** If user pastes real data rows, do not include
  field values containing PII in the output mapping table. Process headers
  only.
- **Upsert external ID guidance:** External ID fields used in upsert
  operations must have "External ID" checked on the field definition in
  Salesforce Setup — flag this requirement explicitly.

---
