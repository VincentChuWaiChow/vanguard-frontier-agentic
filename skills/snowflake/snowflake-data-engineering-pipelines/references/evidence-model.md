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

- Job success is `LIVE-EVIDENCE` that a job ran. It is never evidence of completeness, correctness, or freshness — those need their own evidence, and saying so is the core of this skill.
- Achieved lag is `LIVE-EVIDENCE` from refresh history. Configured lag is `REPOSITORY-EVIDENCE` — an intent, not a measurement.
- Reconciliation is `LIVE-EVIDENCE` only when both sides are counted. A count of the target alone reconciles nothing.
- Idempotency is `UNKNOWN` until the replay behaviour is established from the step's own semantics; assuming it is how duplicates happen.
