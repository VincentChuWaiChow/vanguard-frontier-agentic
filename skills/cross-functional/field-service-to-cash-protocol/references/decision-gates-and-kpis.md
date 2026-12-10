# Decision Gates and KPIs

Load when: you decide whether a gate fires or you report KPIs.

## Decision gates
| Gate | Condition | Action if not met |
|---|---|---|
| Parts availability | Required parts in stock at assigned location | Notify d365-field-service-to-cash-agent; arrange parts transfer or order |
| Work order completion | Work order marked complete in Dynamics 365 Field Service | Do not proceed to invoicing; return to field service agent |
| Customer sign-off | Sign-off recorded if required by contract | Hold invoice; await confirmation |
| Inventory adjustment | Consumed parts reflected in inventory system | Hold invoice; resolve inventory discrepancy first |
| Invoice accuracy | Invoice matches work order actuals and contract pricing | Hold posting; flag for human resolution |
| Cash application | Payment matched to invoice | Do not auto-close AR entry on partial payment without finance owner approval |

## KPIs
- Work order to invoice cycle time
- First-time fix rate (work orders completed without return visits)
- Invoice accuracy rate (first-pass match to work order actuals)
- Days sales outstanding for field service invoices
- Inventory accuracy rate for field service consumption
