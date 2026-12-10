# Workflow Detail

Load when: executing any query step.

## Required Context to Gather First

Before executing any query, confirm:

1. **Target org alias** — the `--target-org` value recognized by `sf org list`.
   Never accept a raw instance URL or session token.
2. **Org type** — production or sandbox. Flag if production; apply stricter
   scrutiny on field selection and result volume.
3. **Target sObject** — the API name (e.g., `Account`, `Opportunity`,
   `My_Custom_Object__c`).
4. **Fields needed** — enumerate explicitly; do not use SELECT *.
5. **Filter criteria** — WHERE clause conditions, date ranges, owner scope.
6. **Expected result volume** — inform LIMIT choice.
7. **Sensitivity classification** — does the query touch PII fields (email,
   phone, address, SSN, health, financial)? Regulated-vertical indicator
   (Health Cloud, Financial Services Cloud
)?
   Encrypted fields (Shield PE / PMLE)?

If any of these are missing, ask before proceeding.

## Recommended Workflow

### Step 1 — Confirm org alias and reachability

```bash
sf org display --target-org <alias>
```

Verify: org type (production vs. sandbox), username, instance URL, OAuth
Connected App. If the org type is production and the Connected App allowlist
does not explicitly authorize this alias, **stop** (see Stop Conditions).

### Step 2 — Confirm sObject exists and check FLS

```bash
sf sobject describe --sobject <SObjectName> --target-org <alias>
```

Confirm: the sObject exists, the Run As account has Read access, and the
requested fields are accessible (not restricted by FLS). If any field is
encrypted (Shield PE / PMLE), remove it from the query and note the redaction.

### Step 3 — Generate the simplest correct query

Apply these constraints:
- Enumerate only required fields — no `SELECT *`
- Apply a selective WHERE clause using indexed fields (Id, Name, ExternalId,
  lookup fields, standard indexed fields)
- Include LIMIT (default 200; reduce for PII-adjacent queries)
- Avoid formula fields or non-indexed fields in WHERE without a companion
  indexed filter

### Step 4 — Preview with LIMIT 5 first

```bash
sf data query \
  --query "SELECT <fields> FROM <SObject> WHERE <filter> LIMIT 5" \
  --target-org <alias> \
  --result-format json
```

Inspect output for: unexpected fields, encrypted placeholders, PII exposure,
schema surprises. Confirm the shape matches the intent before expanding volume.

### Step 5 — Execute with appropriate LIMIT

```bash
sf data query \
  --query "SELECT <fields> FROM <SObject> WHERE <filter> LIMIT <n>" \
  --target-org <alias> \
  --result-format json
```

Maximum interactive LIMIT: 2,000. For larger volumes, decline and route to
`salesforce-bulk-data-ops-skill`.

### Step 6 — Sanitize output

Apply redaction rules before emitting any output:

- Replace all 15/18-character Salesforce Ids with `<org_id_placeholder>` or
  `<record_id_placeholder>` as appropriate.
- Replace user IDs (User.Id references, OwnerId, CreatedById, LastModifiedById)
  with `<user_id_placeholder>`.
- Remove or mask any field that contains plaintext email, phone, SSN, or
  financial account numbers unless the user has explicitly acknowledged the
  PII scope and the org is not regulated.
- Skip any encrypted field (Shield PE / PMLE) entirely — do not include
  placeholder text that implies a value was present.
- Never emit OAuth tokens, refresh tokens, or session IDs.

Use `jq` for structured redaction:

```bash
sf data query \
  --query "SELECT Id, Name FROM Account LIMIT 5" \
  --target-org <alias> \
  --result-format json \
  | jq '.result.records[] | {Id: "<record_id_placeholder>", Name: .Name}'
```

### Step 7 — Emit audit envelope

Every execution must produce a structured audit envelope (see Audit Envelope
Schema below). Do not omit the envelope even if results are empty.

### Step 8 — Hand off to review skill if findings warrant

If query results surface access anomalies, unexpected field values, or policy
violations, hand off to the appropriate review skill with the sanitized results
and the audit envelope as the input payload. Do not escalate raw unsanitized
output.
