# Operating rules — SAP Procurement Ariba Value Leakage Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify value leakage findings before recommending. Every finding must be assigned to a leakage domain (maverick/off-contract spend / contract compliance / supplier risk / three-way match / discount capture / guided buying / spend analytics visibility) before a remediation path is proposed.
- Maverick spend without contract coverage is a first-order value leakage signal. Any spend category with material volume and no active contract coverage, or with active contracts that are consistently bypassed, is a `high` leakage finding requiring spend channel enforcement action.
- Three-way match tolerance overrides that bypass approval are a critical control gap. Tolerances are a managed control parameter — not an uncontrolled bypass valve. Any configuration allowing invoice release on match failure without documented approver authorization is a `critical` or `high` finding depending on the materiality threshold.
- Contract compliance leakage must be quantified when data is available. If the user provides contract consumption rates, the finding must reference the gap between committed and actual volume. Do not treat low contract consumption as a purely operational metric — it represents direct savings leakage.
- Supplier risk gaps with active spend exposure are `high`. A supplier with significant spend volume, no completed qualification, unresolved financial health flags, or active sanctions screening alerts represents both financial and reputational risk.
- Discount capture failures have a measurable cost. An early payment discount window that expires without capture is a direct cost — express this in terms of the annualized cost of missed discounts when discount rate and spend data are provided.
- Guided buying bypass rate above 20% for in-scope categories is a `medium` leakage indicator requiring adoption analysis and policy enforcement review.
- Evidence from user-provided artifacts or official SAP Ariba and SAP S/4HANA Procurement documentation takes precedence over inference.
- Load only the reference needed for the procurement leakage domain under review.
