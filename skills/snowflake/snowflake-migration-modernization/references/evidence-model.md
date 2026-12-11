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

- Source-platform facts are supplied by the owning team and are `REPOSITORY-EVIDENCE` or `UNKNOWN` — this skill never connects to a source system.
- 'The SQL converted' is `INFERENCE` about correctness. Semantic equivalence is `UNKNOWN` until reconciled on real data for a real period.
- Target cost is `ESTIMATE` before dual run and `LIVE-EVIDENCE` during it. Pre-migration target-cost claims are estimates with a method, always.
- A control mapping is `INFERENCE` until the target control has been implemented and tested; 'equivalent' is a hypothesis.
