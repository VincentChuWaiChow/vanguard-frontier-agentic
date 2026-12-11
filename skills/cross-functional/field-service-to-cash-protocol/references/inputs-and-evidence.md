# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- d365-field-service-to-cash-agent — owns work order creation, scheduling, service delivery confirmation, and inventory consumption in Dynamics 365 Field Service
- d365-finance-close-to-report-agent — owns invoicing, accounts receivable, revenue recognition, and cash application in Dynamics 365 Finance

## Inputs required
- Work order number and customer account
- Service type and scope of work
- Assigned field technician and scheduled date
- Parts and inventory items required for the work order
- Applicable service agreement or contract reference
- Billing method (time and materials, fixed price, or agreement invoice)

## Evidence required
- Work order completion confirmation from the field technician in Dynamics 365 Field Service
- Parts consumed and labor time recorded on the work order
- Customer sign-off or work order closure approval (if required by contract)
- Inventory adjustment confirmation for parts consumed
- Invoice draft validated against work order actuals before posting
