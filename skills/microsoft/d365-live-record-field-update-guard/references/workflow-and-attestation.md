# Workflow, rollback and attestation

Load when: planning the PREFLIGHT diff, the PATCH, rollback or the attestation, or checking when the skill applies.

## When to use

- A named set of fields on a single identified Dataverse record must be updated in a controlled, auditable, reversible operation
- The update requires a human-approved, blast-radius-reviewed gate before any write proceeds
- A prior Phase A discovery (d365-live-security-role-guard or similar) identified a specific field value that must be corrected
- Compliance or data-quality remediation requires a traceable single-record mutation with capture of prior state

## PREFLIGHT (dry-run) requirements

Before issuing the PATCH:

1. Authenticate and confirm the application user identity and bound role.
2. Perform a GET on the target record (`/api/data/v9.2/<tableset>(<guid>)?$select=<field1>,<field2>,...`) to retrieve the CURRENT values of all fields to be updated.
3. Emit a diff: CURRENT values vs PROPOSED values for each named field.
4. Confirm the target record exists and is in the expected environment.
5. Confirm no other approval-pending operation targets the same record.
6. Present the diff to the approver for final confirmation before writing.

## Write operation

```http
PATCH [DATAVERSE_ENV_URL]/api/data/v9.2/<tableset>(<record-guid>) HTTP/1.1
Authorization: Bearer <token>
OData-MaxVersion: 4.0
OData-Version: 4.0
If-Match: *
Content-Type: application/json

{
  "<field1>": "<approved-value-1>",
  "<field2>": "<approved-value-2>"
}
```

`If-Match: *` ensures this is an update-only — it will 404 rather than create a new record.

## Rollback path

- Prior field values captured in PREFLIGHT GET must be retained.
- Rollback = PATCH the same record with the captured prior values (inverse operation).
- See ROLLBACK.md for owner, time-box, and verification steps.

## Output attestation

Every completed run must emit:

- Idempotency key (generated before the write; used to detect replay)
- Record of: environment (env-var reference), table, record GUID, fields updated, prior values, new values, approval token reference
- Audit log entry written before and after the write
- Result: success (HTTP 204) or failure with error detail

## Lean operating rules

- Prefer Microsoft Learn documentation through the configured documentation MCP for Dataverse and Power Platform service behavior.
- Use sampled live Dataverse Web API evidence; label it as live configured-environment evidence.
- Never request or accept credential values — env-var names only.
- If the request implies more than one record, bulk operations, delete, ownership change, or security role edit — refuse and explain why this skill cannot perform that operation.
- State what is unknown; documentation proves service behavior, not the environment's deployed state.
