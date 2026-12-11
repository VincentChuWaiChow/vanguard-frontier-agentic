# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Pre-Flight Checklist

Before executing any budget or commitment action, verify all of the following:

1. **Account and project confirmed** — confirm CBC account ID and enterprise project scope.
2. **Current spend level captured** — document current monthly spend for the affected enterprise project or service.
3. **Budget threshold vs current spend delta assessed** — if reducing threshold: confirm the new threshold is above current spend to avoid immediate suspension.
4. **RI/CUD coverage analysis reviewed** — for RI/CUD purchases: confirm utilization data justifies the commitment level.
5. **SMN alert topic verified** — confirm SMN notification topic is bound to the budget before threshold is set.
6. **Approval documented** — obtain explicit written operator approval including account, amount, and term.

## Gate Protocol

This skill requires the 6-step live-guard gate from the maestro. See `skills/huawei/huawei-maestro/SKILL.md` for the full gate protocol. The 6 steps are:

1. **Surface risk** — state the specific risk: service suspension, non-refundable spend, or cost attribution impact.
2. **State irreversibility** — explicitly state whether the action is reversible: RI/CUD purchases are non-refundable; budget threshold reduction takes effect immediately.
3. **Confirm target** — confirm the exact CBC account, enterprise project, and budget or commitment being changed.
4. **Assess blast radius** — enumerate all services and enterprise projects affected by a budget suspension event or cost transfer.
5. **Require rollback path** — for budget threshold changes: document the reverse action (increase threshold). For RI/CUD: state that there is no refund path.
6. **Get explicit written confirmation** — require the operator to state the action, account, amount, and term before proceeding.
