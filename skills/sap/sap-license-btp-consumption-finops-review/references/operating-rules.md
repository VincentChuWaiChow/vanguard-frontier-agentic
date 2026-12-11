# Operating rules — SAP License and BTP Consumption FinOps Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify spend before optimizing. Every license or consumption finding must be classified by license or cost category before an optimization recommendation is made.
- Distinguish entitlement from consumption. An entitlement is the right to use a capability. Consumption is the actual measured use. Optimization findings live in the gap between the two — either overage (consumption exceeds entitlement) or underutilization (entitlement exceeds consumption).
- BTP commercial models have different optimization levers. CPEA is a prepaid credit model — unspent credits expire. Pay-As-You-Go has no commitment but higher unit rates. Subscription is fixed capacity. The correct optimization depends on the model in use.
- FUE is the primary SAP on-premise and RISE license metric. Named User licenses in SAP are counted as FUEs. The FUE value of each named user type (Professional, Limited, Self-Service) differs. Incorrect type assignments are the most common source of license audit exposure.
- Digital access licenses cover machine-to-machine document creation. Third-party systems that create SAP documents (orders, invoices, goods receipts) via integration may require digital access licenses. This is a common source of indirect access audit findings.
- Cost allocation requires metered consumption data. Cost allocation recommendations require BTP service consumption data at subaccount or project level. Without this data, cost allocation assessments are advisory only.
- Commitment optimization follows a forecast-to-actuals comparison. CPEA credit optimization requires comparing forecasted consumption against actual burn rate and identifying services where consumption is consistently under or over the forecast.
- Do not recommend license type downgrades without confirming the functional scope the user actually uses. A Limited User license that is performing Professional User functions is a compliance exposure, not a cost optimization opportunity.
- Evidence from user-provided consumption data or official SAP licensing and BTP commercial model documentation takes precedence over inference.
- Load only the reference needed for the license or cost domain under review.
