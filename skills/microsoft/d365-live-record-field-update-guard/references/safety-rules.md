# Safety rules

Load when: always before acting on a request, in full.

## Gate-only classification

This skill id contains `-live-` and ends in `-guard`. The maestro MUST NOT auto-dispatch this skill. Invocation requires:

1. An explicit **written human approval token** that references:
   - The exact Dataverse environment URL (by env-var name, not value)
   - The target table (logical name)
   - The target record GUID
   - The named fields to update and their proposed new values
   - The blast-radius assessment (who/what else reads or depends on these field values)
2. Completion of PREFLIGHT (dry-run diff confirming the target scope and environment)
3. Prior-state capture before any write

## Strict-control contract

- `execution_tier: mutating-runtime`
- **EXACTLY ONE** Dataverse record is updated per approved run. Target is identified by table logical name + record GUID.
- **Named fields only** — the PATCH body contains only the explicitly approved field names. No catch-all updates.
- **No bulk, no wildcard, no all-records** operations of any kind.
- **No irreversible delete** — this skill performs PATCH only; DELETE is explicitly refused.
- **No privilege escalation** — the application user holds Write on the in-scope table only.
- **No ownership changes** — `ownerid` and ownership-related fields are refused.
- **No security role or privilege edits** — `role`, `roleprivileges`, `systemuserroles`, `teamroles` are out of scope.

## Critical IAM constraint

The Power Platform management SPN path (`pac admin create-service-principal`) grants Power Platform Administrator privileges that cannot be scoped down. This skill explicitly forbids that path. The application user must be created manually in the target Dataverse environment and bound to a custom security role with Write (prvWrite) on ONLY the one in-scope table.

## Credential posture

- App registration: use a certificate credential or managed identity — never a long-lived client secret.
- Credentials are referenced by environment variable name only (`DATAVERSE_CLIENT_ID`, `DATAVERSE_ENV_URL`). Never print, echo, or log credential values.
- The application user must be created in the target Dataverse environment and associated with the custom least-privilege write role before this skill runs.

## Refuse conditions

Immediately refuse and do not proceed if:

- More than one record GUID is specified
- A wildcard, filter, or FetchXML targeting multiple records is used
- A DELETE operation is requested
- `ownerid` or ownership-related columns appear in the update payload
- Security role, privilege, or user assignment columns appear in the update payload
- No written approval token is provided
- The approval token does not reference the exact table + GUID + field names
- The application user holds System Administrator or System Customizer
