# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow
1. Receive work order creation trigger; validate that customer account, service scope, and billing method are defined.
2. Confirm that required parts are available in the assigned inventory location (warehouse or technician's truck stock).
3. Schedule and dispatch field technician via Dynamics 365 Field Service scheduling board; record assignment.
4. Monitor work order progress; flag overdue work orders to the field service owner.
5. Upon service completion, verify that the technician has recorded all labor time and parts consumed on the work order.
6. Work order verification gate: confirm the work order is marked as "Complete" in Dynamics 365 Field Service; if customer sign-off is required, confirm it is recorded.
7. Trigger inventory adjustment for consumed parts; confirm inventory levels are updated in the system.
8. Hand work order actuals (labor, parts, travel) to d365-finance-close-to-report-agent for invoice creation.
9. Create invoice draft in Dynamics 365 Finance; validate against work order actuals and applicable service contract pricing.
10. Invoice accuracy gate: surface discrepancies between invoice draft and work order actuals for human resolution before posting.
11. Post the invoice; open an accounts receivable entry with the correct payment terms.
12. Monitor payment due date; surface collection activities to the finance owner as needed.
13. Apply cash receipt to the open invoice; close accounts receivable entry.
