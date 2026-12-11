# Decision Gates and KPIs

Load when: you decide whether a gate fires or you report KPIs.

## Decision gates

| Gate | Condition | Action |
|---|---|---|
| Evidence completeness | Any control has missing or partial evidence | Pause; escalate to compliance owner; open remediation task |
| Retention / legal-hold | Retention < required period OR legal hold not confirmed | Stop; escalate to Purview admin and legal owner before proceeding |
| Privilege sensitivity | Evidence touches legally privileged communications | Flag; route to legal counsel before inclusion in package |
| Special-category data | Evidence includes health, biometric, or regulated personal data | Stop; confirm jurisdiction and privacy owner before proceeding |

## KPIs
- Percentage of controls with complete, verified evidence before audit window opens
- Number of retention gaps identified and remediated before audit
- Time from control mapping to attestation package delivery
- Number of escalations requiring human intervention
