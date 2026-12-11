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

- An offline metric is `LIVE-EVIDENCE` about a specific evaluation and `INFERENCE` at best about production behaviour. The two are routinely conflated and the conflation is the point of this skill.
- Reproducibility is `UNKNOWN` until every element is pinned: data snapshot, code, dependencies, seeds, hyperparameters. 'It should reproduce' is not evidence.
- Model performance in production is `UNKNOWN` unless compared against realized outcomes. Input and prediction drift are proxies, and they are labelled as proxies.
- Training/serving skew is `UNKNOWN` unless the two computations are the same definition or have been measured against each other.
