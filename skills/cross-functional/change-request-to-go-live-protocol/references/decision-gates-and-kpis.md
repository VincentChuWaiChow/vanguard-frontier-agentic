# Decision Gates and KPIs

Load when: you decide whether a gate fires or you report KPIs.

## Decision gates

| Gate | Condition | Action |
|---|---|---|
| Impact and fit-gap | Critical fit-gap items unresolved or solution design has material gaps | Pause; escalate to project sponsor + Dynamics 365 architect |
| UAT sign-off | UAT not signed off or critical UAT defects open | Stop; escalate to project sponsor; do not proceed to go/no-go |
| Go/no-go | Human go/no-go decision not on record | Hold; do not initiate cutover; require decision from project sponsor + release manager |
| Rollback | Blocking issue during go-live meets rollback criteria | Stop go-live; escalate to project sponsor + release manager for rollback decision |
| Solution Blueprint Review | Solution Blueprint Review not completed | Flag; recommend completing before continuing; mandatory for complex implementations |

## KPIs
- Percentage of go-live readiness checklist items completed before the go/no-go gate
- Number of critical defects open at UAT sign-off gate
- Number of go-live rollbacks triggered
- Hypercare issue resolution time (first response and full resolution)
