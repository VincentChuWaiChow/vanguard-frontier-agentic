# Workflow, rollback, attestation and official sources

Load when: planning the PREFLIGHT, the label write, rollback or the attestation, checking when the skill applies, or citing Graph documentation.

## When to use

- A single file or driveItem must have its sensitivity label upgraded or set as part of a compliance remediation
- The operation requires a human-approved, blast-radius-reviewed gate before any label write proceeds
- A prior compliance discovery identified a specific item that must be labeled to meet a data-classification policy
- Auditable, traceable label application is required for regulatory or governance purposes

## PREFLIGHT (dry-run) requirements

Before issuing the `assignSensitivityLabel` action:

1. Authenticate and confirm the application user identity and consented permissions.
2. Perform a GET on the target driveItem to retrieve the CURRENT sensitivity label:

   ```http
   GET https://graph.microsoft.com/v1.0/drives/{driveId}/items/{itemId}?$select=id,name,sensitivityLabel
   Authorization: Bearer <token>
   ```

3. Confirm the item exists (200 OK). If 404, stop — the item does not exist.
4. Emit the current label (id, display name, assignment method) vs the proposed label.
5. If the proposed label would lower the classification tier, flag this explicitly and confirm justification text is present in the approval token.
6. Present the current vs proposed label to the approver for final confirmation before writing.

## Write operation

```http
POST https://graph.microsoft.com/v1.0/drives/{driveId}/items/{itemId}/assignSensitivityLabel
Authorization: Bearer <token>
Content-Type: application/json

{
  "sensitivityLabelId": "<approved-label-id>",
  "assignmentMethod": "standard",
  "justificationText": "<justification from approval token>"
}
```

Note: `assignSensitivityLabel` is an async action on the Graph API. The response is a long-running operation. Poll the operation status URL until completion before recording the attestation result.

## Rollback path

- Prior sensitivity label ID captured in PREFLIGHT GET must be retained.
- Rollback = call `assignSensitivityLabel` again on the same item with the prior label ID (re-apply prior label).
- See ROLLBACK.md for owner, time-box, and verification steps.

## Output attestation

Every completed run must emit:

- Idempotency key (generated before the write; used to detect replay)
- Record of: tenant (env-var reference), drive ID, driveItem ID, item name, prior label ID + name, new label ID + name, assignment method, justification text, approval token reference
- Audit log entry written before and after the write
- Operation result: success (operation completed) or failure with error detail

## Official sources

- https://learn.microsoft.com/graph/api/driveitem-assignsensitivitylabel?view=graph-rest-1.0
- https://learn.microsoft.com/graph/permissions-reference
- https://learn.microsoft.com/microsoft-365/compliance/sensitivity-labels
- https://learn.microsoft.com/graph/metered-api-overview
- https://learn.microsoft.com/entra/identity-platform/app-only-access-primer
