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

- Every evidence claim carries four attributes: source view, window, documented latency, and retention bound. Missing any one downgrades it to `INFERENCE`.
- A current-state snapshot is `LIVE-EVIDENCE` about today and `UNKNOWN` about the period. This distinction is the most common audit failure and is enforced here.
- A control framework's requirement is `STANDARD-BASED`; that Snowflake supports a mechanism is `DOCUMENTATION-BASED`; that the mechanism operated is `LIVE-EVIDENCE` or it is nothing.
- 'No evidence of violation' inside a view's latency or retention window is `UNKNOWN`, never a clean result.
