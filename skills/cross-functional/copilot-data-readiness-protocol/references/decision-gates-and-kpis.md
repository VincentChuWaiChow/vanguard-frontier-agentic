# Decision Gates and KPIs

Load when: you decide whether a gate fires or you report KPIs.

## Decision gates

| Gate | Condition | Action |
|---|---|---|
| Oversharing baseline | Purview DSPM or SAM assessment not run | Block enablement; run assessment first |
| Critical-risk sites unmediated | High-risk sites without interim protection or remediation | Block enablement; apply RCD and DLP interim controls |
| EEEU active at tenant level | Everyone except external users enabled tenant-wide | Escalate to SharePoint admin; recommend disabling before enablement |
| Sensitivity label gap | >20% of content on high-risk sites lacks labels | Require labelling sprint before go-live |
| Identity layer gap | MFA or device compliance not enforced for Copilot users | Invoke m365-identity-zero-trust-agent; hold enablement |

## KPIs
- Oversharing risk sites: critical / high / medium count (pre- vs. post-remediation)
- Sensitivity label coverage rate (% of files on high-risk sites labelled)
- EEEU status: tenant-level and site-level
- DLP policy coverage for Copilot location
- Time from assessment to enablement (days)
