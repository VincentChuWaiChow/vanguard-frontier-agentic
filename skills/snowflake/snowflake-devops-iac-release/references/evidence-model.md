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

- Provider resource status (stable or preview) is `DOCUMENTATION-BASED` and volatile — carry it with the provider version it was checked against, because it moves between releases.
- A successful plan is `LIVE-EVIDENCE` that the provider can reconcile state, and `INFERENCE` at best about business safety. The two are conflated constantly.
- Environment parity is `UNKNOWN` until compared object by object; 'dev mirrors prod' is a claim, not evidence.
- What the pipeline actually did is `LIVE-EVIDENCE` from query history under the deployment identity — including the manual runs that never appeared in a pull request.
