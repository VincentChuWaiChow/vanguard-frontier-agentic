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

- A configuration is `LIVE-EVIDENCE` of configuration. Recovery capability is a separate claim requiring drill evidence with a date — this distinction is the skill's core.
- Feasible RPO is `INFERENCE` from refresh cadence and history. Proven RPO is `LIVE-EVIDENCE` from a drill, or it does not exist.
- Edition and region capability is `UNKNOWN` until read from the account; documentation establishes only that a capability exists somewhere.
- A dependency's readiness is `UNKNOWN` until its owning team has tested it. An assumption of readiness is the single most common cause of a failed recovery.
