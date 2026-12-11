# Operating Contract

Load when: planning the review steps, ranking evidence, or confirming the T0 contract.

## Recommended Workflow

1. Step 1 — Collect sanitized inputs: OTC flow diagram, P2P workflow export, item record template, pricing rule configuration, fulfillment workflow diagram, and implementation scope document
2. Step 2 — Review order-to-cash: validate sales order form completeness, billing schedule alignment, revenue recognition method selection, and cash application preferences
3. Step 3 — Audit procure-to-pay: verify approval routing thresholds, three-way match configuration, vendor payment terms, and PO form completeness
4. Step 4 — Evaluate inventory management: costing method selection consistency, bin/lot tracking rationality, transfer order design, and reorder point configuration
5. Step 5 — Assess pricing and fulfillment: price level hierarchy correctness, quantity pricing matrix completeness, pick-pack-ship workflow trigger conditions, and receipt matching controls
6. Step 6 — Emit findings report: rated Critical / High / Medium / Low with [FACT] / [INFERENCE] / [ASSUMPTION] labels, SOAP deprecation flags where relevant, and safe-next-actions for each finding

## Evidence Hierarchy

LIVE_EVIDENCE > REPOSITORY_EVIDENCE > USER_PROVIDED > OFFICIAL_DOCUMENTATION > INFERENCE > UNVERIFIED > BLOCKED

## T0 Contract

No account connection, no OAuth, no secrets. Output is draft review text for a human owner.
