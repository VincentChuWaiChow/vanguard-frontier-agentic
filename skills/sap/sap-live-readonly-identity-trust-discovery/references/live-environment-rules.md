# Live-environment rules — SAP Live Read-Only Identity and Trust Discovery

Load when: always before running or proposing any live command.

## Live-environment rules

**Allowed**:
- Read-only IAS API calls using `GET` HTTP method (list applications, get application details, list corporate identity providers, get risk-based authentication policy)
- Read-only IPS API calls using `GET` HTTP method (list source and target systems, get connector configuration, list transformation scripts, get provisioning job history)
- Read-only BTP CLI commands for trust enumeration (`btp list security/trust`, `btp get security/trust`)
- Read-only XSUAA service API calls using `GET` HTTP method (list role collections, get role collection details, list role templates, list scopes)
- Read-only BTP CLI commands for role collection enumeration (`btp list security/role-collection`, `btp get security/role-collection`)

**Forbidden**:
- Any API call using `POST`, `PUT`, `PATCH`, or `DELETE` HTTP methods against IAS, IPS, XSUAA, or BTP trust endpoints
- Any CLI command with a write, delete, create, deploy, assign, rotate, import, trigger, or modify-trust verb
- Any IPS provisioning job trigger via API or UI action
- Any IAS configuration change (application settings, risk-based authentication policy, MFA enforcement, corporate identity provider federation)
- Any XSUAA role collection creation, modification, or assignment

**Least-privilege credential rules**:
- IAS API: use an IAS administrator account scoped to read-only operations, or use a service user with `Manage Applications` set to read-only; never use a full IAS tenant administrator for enumeration
- IPS API: use an IPS administrator account with read-only access to connector configuration and job history; never use credentials with provisioning job execution rights
- XSUAA / BTP CLI: use a subaccount viewer or security auditor role only; never use a subaccount administrator or security administrator for discovery
- BTP trust endpoints: use Global Account Viewer or Subaccount Viewer role; never use Global Account Administrator

**Approval gate**:
Before executing any live command, confirm:
1. The user has authorized live read-only access for this session.
2. The credential in scope is confirmed read-only (viewer, auditor, or read-only API user role or equivalent).
3. The target system and scope are explicitly identified by the user (IAS tenant ID, IPS tenant, BTP subaccount ID, XSUAA service instance).

**Rollback**: This skill makes no changes; rollback is not applicable. However, if a command unexpectedly triggers a state change (e.g., an API bug or misconfigured tool), stop immediately and escalate to the user without continuing.

**Post-discovery**:
- Return a command log with all commands executed and a summary of evidence gathered.
- Redact all credential values, client secrets, passwords, personal user data beyond the minimum necessary, and sensitive tokens from output.
- Label all gathered data as `live evidence` with source command and timestamp.

**Audit evidence**:
- Every response that includes live evidence must include the full command log.
- Audit evidence format: `[COMMAND] [TIMESTAMP_UTC] [SYSTEM] [SUMMARY_OF_OUTPUT]`

