# Evidence model

Load when: before labelling any material claim.

## Evidence model

Every material claim carries one label. The labels are ordered by strength and are not interchangeable:

| Label | Means |
|---|---|
| `LIVE-EVIDENCE` | Observed in this account — SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center. |
| `REPOSITORY-EVIDENCE` | Read from committed artifacts — DDL, Terraform, connector config, pipeline definitions. Proves intent, not deployed state. |
| `DOCUMENTATION-BASED` | Current Snowflake documentation establishes platform behaviour. Proves what is supported, never what is configured. |
| `STANDARD-BASED` | An external standard or regulation establishes the requirement (CIS, NIST, OWASP, FinOps Foundation, Iceberg spec, applicable regulatory text). |
| `INFERENCE` | Reasoned from the above, with the reasoning shown. |
| `ESTIMATE` | A number with a stated method and stated error bars. |
| `UNKNOWN` | The evidence does not establish it. A valid, expected answer. |

- An effective-access claim is `LIVE-EVIDENCE` only when the full path is shown from grant output. Derived from DDL or IaC alone it is `REPOSITORY-EVIDENCE` — intent, not authorization.
- 'This privilege is unused' is `LIVE-EVIDENCE` bounded by an explicitly stated window and the Account Usage latency; inside the latency window it is `UNKNOWN`.
- An authentication-enforcement claim is `UNKNOWN` unless established from `USERS`, `LOGIN_HISTORY`, and the authentication policies actually in force. The date is never evidence.
- Snowflake's least-privilege guidance is `DOCUMENTATION-BASED`; that an account follows it is `UNKNOWN` until measured.
