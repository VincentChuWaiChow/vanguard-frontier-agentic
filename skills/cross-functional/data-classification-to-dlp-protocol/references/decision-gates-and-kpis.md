# Decision Gates and KPIs

Load when: you decide whether a gate fires or you report KPIs.

## Decision gates

| Gate | Condition | Action |
|---|---|---|
| Classification taxonomy | Taxonomy is undefined, incomplete, or contradictory | Pause; escalate to data owner + compliance owner |
| DLP coverage | Regulated data type has no DLP policy or no protective action | Stop; escalate to Purview admin + data owner |
| Label adoption | Adoption rate below threshold for regulated data types | Flag; escalate to data owner for adoption improvement |
| Special-category data | Health, biometric, or sensitive personal data in scope | Confirm jurisdiction and privacy owner before proceeding |
| Copilot surface exposure | Sensitivity label configuration affects Copilot data grounding | Escalate to m365-copilot-readiness-governance-agent for Copilot-specific DLP assessment |

## KPIs
- Percentage of regulated data types with a defined sensitivity label and active DLP policy
- Label adoption rate for regulated data types across in-scope workloads
- Number of DLP coverage gaps identified and remediated per review cycle
- Time from classification taxonomy approval to DLP policy deployment
