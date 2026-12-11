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

- A declared relationship in a semantic view is `REPOSITORY-EVIDENCE` — an assertion. It becomes `LIVE-EVIDENCE` only after a uniqueness check on the key.
- 'The metric is correct' is meaningless without a stated definition; without one the claim is `UNKNOWN`, not `INFERENCE`.
- A reconciliation to an independently computed figure is the strongest evidence available here. Matching a prior run is `INFERENCE` about stability, not evidence of correctness.
