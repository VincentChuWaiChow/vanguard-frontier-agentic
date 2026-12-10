# Decision Gates and KPIs

Load when: you decide whether a gate fires or you report KPIs.

## Decision gates
| Gate | Condition | Action if not met |
|---|---|---|
| Subledger close | All subledgers closed with zero unexplained differences | Halt general ledger close; escalate to subledger owner |
| Bank reconciliation | All bank accounts reconciled with documented items | Halt; escalate unexplained items above materiality threshold to finance owner |
| Currency revaluation | Revaluation run confirmed with approved FX rates | Hold close; validate rate source |
| Ledger-to-subledger match | Zero unexplained difference | Halt; investigate and resolve before proceeding |
| Reconciliation sign-off | Finance owner approved the reconciliation package | Do not prepare or publish financial statements |
| Report certification | Finance owner certified statements as accurate | Block fabric-power-bi-business-insights-governance-agent from publishing reports |

## KPIs
- Period close cycle time (period end date to final close certification)
- Reconciliation first-pass rate (% of accounts reconciled without human intervention)
- Number of post-close adjustments (target: zero material adjustments post-certification)
- Report certification lead time (time from close completion to certified report distribution)
- Audit finding rate related to period close (target: zero repeat findings)
