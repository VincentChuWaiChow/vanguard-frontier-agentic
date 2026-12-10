# Workflow and decision gates

Load when: walking the numbered workflow or applying a decision gate.

## Workflow
1. Receive opportunity handoff from d365-sales-revenue-operations-agent; verify stage is "Qualified" or "Proposal Accepted".
2. Validate that a signed quote or accepted purchase order exists before advancing to order creation.
3. Invoke credit check gate: if customer exceeds credit limit, pause and escalate to finance owner; do not proceed.
4. Confirm order accuracy: line items, pricing, delivery terms, and tax treatment match the accepted quote.
5. Trigger order confirmation in Dynamics 365 Supply Chain Management via d365-supply-chain-plan-to-produce-agent.
6. Monitor fulfillment: picking, packing, and shipping status against promised delivery date.
7. Generate packing slip / delivery note upon shipment; hand off to d365-finance-close-to-report-agent for invoice generation.
8. Validate invoice against sales order and packing slip before posting; flag discrepancies for human review.
9. Post invoice and initiate accounts receivable tracking; apply revenue recognition rule per contract classification.
10. Confirm cash receipt and settlement; close the revenue cycle and update opportunity as "Closed Won".

## Decision gates
| Gate | Condition | Action if not met |
|---|---|---|
| Credit check | Customer credit within approved limit | Pause; escalate to finance credit manager |
| Order accuracy | Line items and pricing match accepted quote | Return to d365-sales-revenue-operations-agent for correction |
| Inventory availability | Stock confirmed before order confirmation | Notify d365-supply-chain-plan-to-produce-agent; assess ATP date |
| Revenue recognition | Contract classification confirmed | Escalate to d365-finance-close-to-report-agent and finance owner |
| Invoice match | Invoice matches order and packing slip | Hold posting; flag discrepancy for human review |
