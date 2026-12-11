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

- Connector health is `LIVE-EVIDENCE` that a process is running. Ingestion completeness is a separate claim requiring an end-to-end count comparison; conflating them is the domain's defining error.
- A lifecycle status (deprecated, recommended, retiring) is `DOCUMENTATION-BASED` and volatile — it carries a verification date or it is not used.
- An end-of-life date that no primary source states is `UNKNOWN`. Report `Status: unresolved` and the action to verify, rather than a plausible date.
- A delivery guarantee is `INFERENCE` unless the mechanism is named at every hop.
