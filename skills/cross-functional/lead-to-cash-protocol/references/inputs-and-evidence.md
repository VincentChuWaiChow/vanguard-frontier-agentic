# Inputs and evidence

Load when: collecting required inputs or checking evidence before advancing a stage.

## Inputs required
- Opportunity or sales order identifier
- Legal entity and currency
- Requested delivery date or fulfillment window
- Revenue recognition method (ASC 606 / IFRS 15 classification if applicable)
- Credit limit status for the customer account
- Applicable pricing agreement or trade agreement reference

## Evidence required
- Opportunity stage confirmation from d365-sales-revenue-operations-agent
- Credit check outcome from finance or credit management system
- Inventory availability signal from d365-supply-chain-plan-to-produce-agent
- Revenue recognition classification from d365-finance-close-to-report-agent
- Approval chain documentation for discount exceptions above threshold
