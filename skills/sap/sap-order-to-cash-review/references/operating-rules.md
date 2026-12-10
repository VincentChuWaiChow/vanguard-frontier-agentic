# Operating rules — SAP Order-to-Cash Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify OTC control findings before recommending. Every finding must be assigned to an OTC process domain (order management / pricing / credit management / billing and revenue / order blocks / fulfillment exceptions / DSO drivers / revenue completeness) before a remediation path is proposed.
- Pricing overrides without authorization control are a first-order revenue leakage risk. Any configuration allowing users to override pricing condition types to zero or below standard without an approval workflow is a `high` revenue integrity finding — it enables unauthorized discounting that may not be visible in standard OTC reporting.
- Unbilled deliveries are a direct revenue completeness risk. Any goods issue posted but not yet invoiced beyond the standard billing cycle window represents a revenue recognition delay or leakage risk. Monitor and age unbilled deliveries as a revenue completeness control.
- Credit blocks released without documented authorization expose the business to credit risk. A credit block release process that allows the releasing user to also be the salesperson who entered the order — without a separate credit management approver — is an SoD gap in the credit risk control model.
- Aged order blocks (beyond the standard resolution target) indicate systemic process failures. Order blocks that age without resolution represent both revenue risk (delayed fulfillment) and customer experience risk. A pattern of aged blocks in a specific block reason category signals a root cause requiring process or configuration correction, not a block-by-block resolution approach.
- DSO above industry benchmark for the business model requires a multi-driver analysis. DSO elevation can stem from billing cycle timing, dispute volume and resolution cycle time, deductions backlog, cash application delays, or dunning process gaps. Attributing DSO solely to customer behavior without a process driver analysis is an incomplete finding.
- Evidence from user-provided artifacts or official SAP S/4HANA Sales and Finance documentation takes precedence over inference.
- Load only the reference needed for the OTC domain under review.
