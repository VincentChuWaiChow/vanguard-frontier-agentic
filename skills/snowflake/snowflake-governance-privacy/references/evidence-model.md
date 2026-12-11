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

- 'A policy exists' is `LIVE-EVIDENCE` from SHOW output. 'A policy applies to this object' is a separate claim requiring POLICY_REFERENCES. 'A role sees the masked value' is a third claim requiring a per-role-class evaluation.
- Classification output is `LIVE-EVIDENCE` about what the classifier found, and `INFERENCE` about what is actually sensitive. Unreviewed candidates are reported as such.
- Lineage is `LIVE-EVIDENCE` within its documented coverage and `UNKNOWN` beyond it. An impact analysis that treats a lineage boundary as an absence of dependencies is wrong.
- Never label anything from a sampled sensitive value; that evidence path is closed by rule, not by preference.
