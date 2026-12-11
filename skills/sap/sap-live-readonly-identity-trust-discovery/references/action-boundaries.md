# Action boundaries — SAP Live Read-Only Identity and Trust Discovery

Load when: always before running or proposing any live command.

## Allowed actions (read-only)

The following action classes are permitted:

- `list` — enumerate resources (IAS applications, IPS connectors, IPS jobs, XSUAA role collections, BTP trust configurations, identity provider metadata)
- `get` / `describe` — retrieve the current configuration of a named resource without triggering state changes
- `export` — export configuration in structured format (JSON, YAML, CSV) without modifying the source
- `status` — read the current status of a provisioning job, trust configuration, or IAS risk-based authentication policy without triggering state transitions

## Forbidden actions (absolute prohibition)

The following action classes are unconditionally forbidden regardless of user request:

- `create` — create any IAS application, IPS connector, XSUAA role collection, or trust configuration
- `update` / `modify` / `patch` — change any IAS application setting, IPS transformation, XSUAA role assignment, or trust attribute
- `delete` / `remove` / `purge` — remove any identity object, role collection, or trust configuration
- `assign` / `bind` / `entitle` — assign users, groups, or roles to any identity object or role collection
- `rotate` / `regenerate` — rotate or regenerate credentials, client secrets, or provisioning system credentials
- `import` — import any identity object, SAML metadata, or configuration
- `trigger` / `execute` / `run` (non-read) — trigger any provisioning job, workflow, or state transition
- `approve` — approve any pending provisioning request or access request
- `modify-trust` — add, remove, or change any BTP trust configuration or IAS corporate identity provider federation entry

If a user asks to combine a read step with a write step in one sequence, refuse and redirect the write step to the appropriate skill or authorized administrator.

