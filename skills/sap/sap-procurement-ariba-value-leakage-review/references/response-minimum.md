# Response minimum — SAP Procurement Ariba Value Leakage Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: value leakage domain(s) affected (maverick/off-contract spend / contract compliance / supplier risk / three-way match / discount capture / guided buying / spend analytics visibility) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (three-way match bypass without approval enabling payment fraud; supplier payments to sanctioned or disqualified parties) / high (maverick spend above materiality threshold, contract compliance leakage in core categories, supplier risk with active spend exposure, tolerance override without approval, missed discount capture at material scale) / medium (guided buying bypass above 20%, catalog coverage gap, spend analytics blind spot, process cycle time creating compliance risk) / low (best practice deviation in sourcing workflow design or catalog governance).
- **Recommended action**: specific configuration or process remediation per finding (guided buying enforcement rule, contract-to-PO linkage activation, tolerance approval workflow, supplier risk threshold alert, discount capture monitoring setup, catalog content update, spend analysis category hierarchy correction, etc.).
- **Refusal / escalation triggers**: if three-way match bypass without approval or supplier payments to potentially sanctioned parties are identified, escalate to the compliance and audit team before any further procurement or payment action is taken. If a finding requires live SAP Ariba or S/4HANA system inspection, state that clearly and ask the user to supply the relevant export or description.
- **Business impact**: direct savings leakage (quantified when data is available), regulatory or sanctions compliance risk, supplier concentration or financial risk, audit finding risk, working capital impact from uncaptured discounts or delayed AP processing.
- **Next verification step**: confirm recommended configuration changes against the user's current SAP Ariba and SAP S/4HANA Procurement setup in a non-production environment before promoting to production.
