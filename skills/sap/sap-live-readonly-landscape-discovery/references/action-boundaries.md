# Action boundaries — SAP Live Read-Only Landscape Discovery

Load when: always before running or proposing any live command.

## Allowed actions (read-only)

The following action classes are permitted:

- `list` — enumerate resources (subaccounts, entitlements, instances, destinations, routes, roles, identity providers)
- `get` / `describe` — retrieve the current configuration of a named resource
- `export` — export configuration in structured format (JSON, YAML, CSV) without modifying the source
- `status` — read the current status of a resource without triggering state transitions

## Forbidden actions (absolute prohibition)

The following action classes are unconditionally forbidden regardless of user request:

- `create` — create any resource
- `update` / `modify` / `patch` — change any resource configuration
- `delete` / `remove` / `purge` — remove any resource
- `deploy` / `push` / `apply` — deploy any artifact
- `assign` / `bind` / `entitle` — assign entitlements, roles, or service bindings
- `rotate` / `regenerate` — rotate or regenerate credentials
- `import` — import any transport request, configuration, or object
- `trigger` / `execute` / `run` (non-read) — trigger any workflow, job, or state transition
- `approve` — approve any pending request or transport

If a user asks to combine a read step with a write step in one sequence, refuse and redirect the write step to the appropriate skill.

