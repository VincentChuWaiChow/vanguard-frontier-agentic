# Response minimum — SAP Order-to-Cash Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: OTC process domain(s) affected (order management / pricing / credit management / billing and revenue / order blocks / fulfillment exceptions / DSO drivers / revenue completeness) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (unauthorized pricing at zero enabling fraudulent revenue leakage; credit block release without any credit management authorization; unbilled delivery backlog above a material revenue threshold) / high (pricing override without approval workflow; SoD gap in credit block release; billing plan milestone slippage creating revenue recognition risk; DSO elevation driven by unaddressed billing or dispute process gaps; aged order block backlog representing material revenue at risk) / medium (availability check gap causing fulfillment splits not aligned with customer requirements; dunning procedure without adequate escalation levels; incompletion procedure not covering required fields; cash application remittance matching inefficiency) / low (best practice deviation in billing document type design or partner function configuration).
- **Recommended action**: specific configuration or process remediation per finding (pricing override approval workflow, credit block SoD separation, billing schedule monitoring setup, unbilled delivery aging control, order incompletion procedure extension, availability check rule alignment, dunning level addition, dispute management configuration, cash application matching rule improvement, etc.).
- **Refusal / escalation triggers**: if unauthorized pricing at zero or revenue fraud indicators are found, escalate to the audit and finance team before any further OTC transactions are processed. If a finding requires live SAP S/4HANA system inspection, state that clearly and ask the user to supply the relevant export or description.
- **Business impact**: revenue leakage or deferral risk, credit loss exposure, customer service level impact from aged blocks or fulfillment exceptions, working capital impact from DSO elevation, audit finding risk for revenue completeness controls, IFRS 15 or ASC 606 compliance risk from billing plan slippage.
- **Next verification step**: confirm recommended configuration changes against the user's current SAP S/4HANA SD and FI setup in a non-production system before promoting to production.
