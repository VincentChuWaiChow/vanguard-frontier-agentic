# Live environment access — SAP Guarded Transport Import

This reference defines credential setup, role requirements, command restrictions by step, and audit log format for guarded transport import sessions.

## Credential requirements

### STMS (ABAP Transport Management)

Required authorization objects for the transport import user:
- `S_TRANSPRT` with `ACTVT = 03` (display) — for step 8 (read-only current state)
- `S_TRANSPRT` with `ACTVT = 42` (import) — for step 14 (execute approved import), scoped to target system only
- `S_TCODE`: SE10 (display), STMS (display and import), no development transactions

Never use:
- A user with `SAP_ALL` or BASIS administrator profile
- A developer user (S_DEVELOP with ACTVT 01/02) for transport import execution
- A user with `S_TRANSPRT ACTVT = 06` (delete) — transport deletion is never permitted by this skill

### CTS+ Service User

Required role: CTS+ Transport Manager scoped to the specific CTS+ system
Not permitted: CTS+ System Administrator role (grants transport route modification rights)

### SAP Cloud TMS

Required role: **Transport Operator** scoped to the specific transport node
Not permitted: **Transport Administrator** role (grants delete and route configuration rights)

OAuth token scope: minimum required for `/v2/nodes/{nodeId}/transportRequests` GET and `/v2/nodes/{nodeId}/transportRequests/{trId}/deploy` POST only.

Never request broader scopes. Never store OAuth tokens in plaintext in any output.

## Step-by-step access matrix

| Step | Live system access | Access type | Credential scope |
|------|--------------------|-------------|-----------------|
| 1–7 | None | Advisory only | Not applicable |
| 8 | STMS / CTS+ / Cloud TMS | Read-only | S_TRANSPRT ACTVT=03 / Cloud TMS Transport Operator GET |
| 9 | STMS / Cloud TMS (if dry-run supported) | Read-only or dry-run | S_TRANSPRT ACTVT=03 / Cloud TMS Transport Operator GET |
| 10–13 | None | Advisory only | Not applicable |
| 14 | STMS / CTS+ / Cloud TMS | Mutating — import only | S_TRANSPRT ACTVT=42 / Cloud TMS Transport Operator POST (approved TRs only) |
| 15 | STMS / Cloud TMS | Read-only | S_TRANSPRT ACTVT=03 / Cloud TMS Transport Operator GET |
| 16–17 | None | Reporting only | Not applicable |

## Audit log format

Every command executed (steps 8, 14, 15) must be logged before execution:

```
[TRANSPORT_AUDIT_LOG]
Step: <step number and name>
Timestamp (UTC): <ISO 8601>
System: <ABAP SID + client OR Cloud TMS node ID>
Tool: <STMS | CTS+ API | Cloud TMS API>
Command/API call: <exact command or API endpoint, credentials omitted>
TR(s) in scope: <list of transport request numbers>
Output summary: <one-line summary>
Errors/Warnings: <none | list>
Redactions applied: <yes/no>
Approval gate cleared: <yes (step 13 documented) | not yet reached>
```

## Pre-execution gate checklist (step 13 → step 14)

Before executing any import command, all of the following must be true:

- [ ] Step 1: Transport type and content category classified
- [ ] Step 2: Target system SID, client, and tier confirmed
- [ ] Step 3: Criticality level assigned
- [ ] Step 4: Requester name and role documented
- [ ] Step 5: Approver name, role, and identity documented
- [ ] Step 6: Change management ticket number confirmed
- [ ] Step 7: Complete TR list with descriptions documented
- [ ] Step 8: Read-only current state snapshot obtained (live evidence on record)
- [ ] Step 9: Diff/dry-run completed or documented exception on record
- [ ] Step 10: Blast radius document confirmed
- [ ] Step 11: Rollback procedure documented and confirmed feasible
- [ ] Step 12: SoD confirmed — requester and approver are different individuals
- [ ] Step 13: Explicit written approval from authorized approver on record

If any item is unchecked, refuse step 14 execution until it is resolved.

Load when: touching any live system or reviewing allowed and forbidden operations.

## Live-environment rules

**Allowed** (step 8 only — read-only current state):
- STMS display transactions (read-only transport queue inspection)
- CTS+ API GET calls to read import queue status
- SAP Cloud Transport Management Service GET API calls
- Read-only import log inspection

**Allowed** (step 14 only — after all prior steps confirmed):
- STMS import execution for approved transport requests
- CTS+ API import trigger for approved requests
- SAP Cloud Transport Management Service import trigger for approved requests

**Forbidden** (all other contexts):
- Any import command before step 13 approval gate is cleared
- Any import of a transport not on the approved TR list from step 7
- Any modification to transport route configuration
- Any deletion of transport requests from the queue without explicit user instruction
- Any ABAP system access with developer-level credentials (use transport administrator role only)

**Least-privilege credential rules**:
- STMS: use a user with `S_TRANSPRT` import authorization for the specific target system only; not BASIS administrator
- CTS+: use a service user with CTS+ transport manager role scoped to the specific transport route
- SAP Cloud TMS: use a Transport Operator role scoped to the specific transport node; not Transport Administrator with delete rights

**Approval gate (step 13)**:
Before step 14 execution, confirm:
1. All steps 1–12 are documented and evidence is on record.
2. The approver from step 5 has provided explicit written approval in this session.
3. The approver is a different person from the requester.
4. The approval explicitly names the transport requests to be imported.

**Rollback**:
- The rollback plan from step 11 must be documented before step 14 begins.
- If post-import verification (step 15) reveals errors, stop immediately and escalate to the approver before any further action.
- Do not attempt self-recovery imports without a new 17-step sequence.

**Post-import (step 15)**:
- Read the import log for all ERROR, WARNING, and ABAP short dump entries.
- Run the smoke test or business process check specified in the blast radius document.
- Document the verification result as `live evidence`.

**Audit (step 16)**:
- Produce a complete record of all 17 steps, evidence gathered, commands executed, timestamps, approval statement, and verification results.
- Retain audit record for the session and deliver to the approver and change manager.
