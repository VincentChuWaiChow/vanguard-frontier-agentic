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

- A baseline is `LIVE-EVIDENCE` only when captured before the work. Reconstructed afterwards it is `ESTIMATE` at best, and it should be labelled as one every time it is used.
- Every financial figure is `ESTIMATE` with a stated method and stated assumptions. There are no measured currency figures in a forward-looking business case.
- Attribution is `INFERENCE` with a stated range, or it is `UNKNOWN`. It is never asserted as fact when several things changed at once.
- Adoption is `LIVE-EVIDENCE` from usage data, and it is the one term in most business cases that can actually be measured directly. Use it.
