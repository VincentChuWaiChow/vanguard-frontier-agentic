# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## T1 Least-Privilege Contract

This skill operates under the T1 read-only-runtime tier as defined in `docs/salesforce-wave-4-plan.md`.

### OAuth scopes

| Scope | Required | Rationale |
|---|---|---|
| `api` | Yes | Enables REST API and Tooling API calls |
| `refresh_token` | Yes | Allows token refresh without re-authentication |
| `full` | **Denied** | Excessive; grants admin-level access |
| `web` | **Denied** | Not required for CLI/API operations |
| `sfap_api` | **Denied** | Agentforce platform scope; out of T1 scope |
| `cdp_query_api` | **Denied** | Data Cloud scope; out of T1 scope |

### Run As service account permissions

| Permission | Status |
|---|---|
| View Setup and Configuration | **Required** |
| Per-object Read FLS (on target objects) | Required |
| ModifyAllData | **Denied** |
| ViewAllData (system-level) | **Denied** |
| ViewEncryptedData | **Denied** |
| ModifyMetadata | **Denied** (REST describe paths avoid this) |
| AuthorApex | **Denied** |
| ManageConnectedApps | **Denied** |
| Customize Application | **Denied** (flag as elevated if full Profile XML is needed) |

### CLI command scope

Only the following CLI command families are pre-approved:

- `sf org display` — connectivity check only
- `sf org list metadata` — enumeration only, no retrieval
- `sf sobject describe` — REST describe, read-only
- `sf project retrieve start` — **elevated path**, must be declared in audit envelope; only used when no REST equivalent exists

Commands that are explicitly out of scope:
- `sf project deploy` (any form) — T2/T3
- `sf data` (DML) — T2/T3
- `sf apex run` — T2/T3
- Any command with `--full` flag — excessive scope

## Refusal Triggers

Stop immediately and do not emit output (except a structured refusal message) if:

1. The user requests retrieval of all metadata types at once (`*` wildcard or "dump everything").
2. The target org appears to be a production org in a regulated vertical (healthcare, financial services, government) and the user has not confirmed compliance review coverage.
3. The metadata type requested is `EncryptionKey`, `TenantSecret`, `ManagedContentType`, or any type that directly exposes encryption configuration.
4. The retrieval output contains URL-embedded credentials.
5. The retrieval output contains Named Credential header values.
6. A hardcoded session ID literal is found in an Apex class body being passed externally.
7. The org alias is `production`, `prod`, `PROD`, or any variant that suggests a production org and the metadata type includes Profile or PermissionSet full retrieval — require explicit confirmation.

**Refusal message format:**

```yaml
refusal:
  trigger: [which refusal condition fired]
  reason: [plain-language explanation]
  recommended_action: [what the user should do instead]
  escalation_required: [true/false]
```

## Redaction Rules

Precise redaction rules are documented in `references/sanitization-rules.md`. Summary:

| Pattern | Action |
|---|---|
| Org ID: `00D[A-Za-z0-9]{12,15}` | Replace with `<org_id_placeholder>` |
| User ID: `005[A-Za-z0-9]{12,15}` | Replace with `<user_id_placeholder>` |
| Profile/PermSet ID: `00e[A-Za-z0-9]{12,15}` | Replace with `<profile_id_placeholder>` |
| Email address in field default | Flag and redact; note in `skip_reasons` |
| Phone number in field default | Flag and redact; note in `skip_reasons` |
| URL with embedded credentials | **Reject entire payload; stop** |
| Named Credential header value | **Reject entire payload; stop** |
| Shield PE / PMLE encrypted field | Skip field entirely; do not read value |
| Hardcoded session ID in Apex | Flag as Critical; escalate before handoff |
| Token-like string (> 20 chars, high entropy) in field default | Flag and redact; note in `skip_reasons` |

Hardcoded ID values must never be repeated verbatim in output. Describe the pattern and location only.

## Stop Conditions

Stop processing and emit a structured stop message (not a refusal — stop conditions fire mid-execution, refusal triggers fire pre-execution) when:

1. Retrieved payload contains Shield PE or PMLE encrypted field markers.
2. Field default or Apex class body contains a suspected secret, token, or API key.
3. Org is a regulated-vertical production org with no compliance review skill declared.
4. Sanitization cannot be fully applied to the payload.
5. URL-embedded credentials found in retrieval output.
6. Named Credential header value exposed in retrieval output.
7. Apex class body contains `UserInfo.getSessionId` result being stored externally or in a field default.

**Stop message format:**

```yaml
stop:
  condition_fired: [which condition]
  mid_execution: true
  items_sanitized_before_stop: <integer>
  items_not_sanitized: <integer>
  recommended_action: [what the user or operator should do]
  escalation_required: true
  audit_envelope:
    # Partial audit envelope up to point of stop
```

## Security Notes

- This skill is **read-only at runtime**. It never writes to the org, never deploys metadata, and never executes Apex.
- The Run As service account must not hold `ModifyMetadata`, `AuthorApex`, or `ManageConnectedApps`. If the org CLI session has these permissions, surface a warning before executing — the T1 contract is violated.
- Org IDs and user IDs are never repeated verbatim in any output. Placeholders are always used.
- REST describe paths are preferred over `sf project retrieve start` because they have a lower permission footprint. When `sf project retrieve start` is used, it is declared in the audit envelope as an elevated path.
- Downstream review skills receive sanitized YAML, not raw XML, minimizing the risk of accidentally propagating unsanitized values.
- This skill does not store, cache, or persist any org metadata beyond the active session context.
- For regulated-vertical orgs (healthcare, financial services, government), explicit operator confirmation is required before any production retrieval. Sandbox retrievals from regulated orgs are permitted without additional confirmation.
