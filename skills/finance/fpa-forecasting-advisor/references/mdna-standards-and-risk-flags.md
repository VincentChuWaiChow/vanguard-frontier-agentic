# Part 7 — MD&A Support, Best Practices, and Mandatory Advisory Note

Load when: supporting MD&A, checking FP&A standards, modelling error flags or official URLs.

## Part 7 — MD&A Support, Best Practices, and Mandatory Advisory Note

### 7.1 MD&A Narrative Support

The Management's Discussion and Analysis (MD&A) section of public company filings (SEC Form 10-K / 10-Q; IFRS Management Commentary; UK Strategic Report) requires narrative explanation of financial results, including BvA comparisons, known trends, and forward-looking factors.

**FP&A's role in MD&A:**
- Provide the variance analysis narrative underlying the quantitative disclosures.
- Identify "known trends or uncertainties" (SEC Reg S-K Item 303 / 17 CFR § 229.303) that are reasonably likely to have a material effect on financial condition.
- Prepare the liquidity and capital resources section, including covenant compliance status and free cash flow reconciliation.
- Draft the critical accounting estimate disclosures related to revenue recognition (ASC 606 variable consideration; IFRS 15.122) and impairment testing where forecast assumptions are key inputs.

**Forward-looking statement safe harbor:** SEC Rule 10b-5 and the Private Securities Litigation Reform Act of 1995 (PSLRA) provide safe harbor for forward-looking statements accompanied by meaningful cautionary language identifying important factors that could cause actual results to differ materially. FP&A teams must coordinate with legal counsel before including forward-looking statements in public disclosures.

### 7.2 Key FP&A Standards and Frameworks Reference

| Standard / Framework | Organization | Relevance to FP&A |
|---|---|---|
| **ASC 606 / IFRS 15** | FASB / IASB | Revenue recognition timing — directly affects revenue forecast-to-actual comparison |
| **ASC 842 / IFRS 16** | FASB / IASB | Lease treatment — affects EBITDA forecast; ROU asset in balance sheet model |
| **ASC 350-40 / IAS 38** | FASB / IASB | Internal-use software / intangible capex vs. opex — affects R&D and CapEx budget |
| **ASC 330 / IAS 2** | FASB / IASB | Inventory valuation — standard cost variances; abnormal cost expensing |
| **ASC 230 / IAS 7** | FASB / IASB | Cash flow statement — direct vs. indirect method; classification of interest paid |
| **SEC Reg S-K Item 303** | SEC | MD&A disclosure requirements — known trends; material variance disclosure |
| **PSLRA (1995)** | US Congress | Safe harbor for forward-looking statements in public filings |
| **CGMA Finance Business Partner Competency Framework** | CGMA / AICPA-CIMA | FP&A professional competency standards |
| **AFP FP&A Guide** | Association for Financial Professionals | Best practices for planning, budgeting, and forecasting |
| **Gartner xP&A Research** | Gartner | Extended planning and analysis platform selection and integration |
| **UK FRS 102 Section 3 / Section 20** | FRC | Financial statement presentation; lease treatment for UK entities |

### 7.3 Common FP&A Modeling Errors and Risk Flags

| Error | Risk | Mitigation |
|---|---|---|
| **Circular references without iterative calculation** | Model crashes or returns incorrect values | Audit formula dependencies; use iterative calculation flag only where intentional |
| **Hardcoded assumptions inside formula chains** | Driver change does not flow through to output | Enforce single-input-cell discipline; use named ranges or structured references |
| **Balance sheet does not balance** | Model is mechanically broken; cash flow statement unreliable | Add balance check row; investigate imbalance before using model for decisions |
| **Revenue recognized at booking date without recognition waterfall** | Overstates near-term revenue vs. ASC 606 / IFRS 15 | Model deferred revenue schedule; align recognized revenue to delivery milestones |
| **Ignoring lease liability in cash flow model (ASC 842 / IFRS 16)** | Understates debt service and financing outflows | Include lease principal payments in financing activities; lease interest in operating |
| **Confusing forecast with target** | Gaming; forecast bias; management mistrust | Separate forecast (expectation) from target (performance management) |
| **Assuming prior-year growth rate without driver basis** | Incremental budgeting masquerading as driver-based | Require explicit driver decomposition for every major revenue and cost line |
| **Not stress-testing covenant compliance in downside scenario** | Covenant breach risk undetected until too late | Model debt covenants explicitly; show headroom in downside scenario |

### 7.4 Official Documentation URLs

| Resource | URL | Access |
|---|---|---|
| **ASC 606** (Revenue from Contracts with Customers) | [asc.fasb.org](https://asc.fasb.org/) → search "606" | Free with registration |
| **IFRS 15** (Revenue from Contracts with Customers) | [ifrs.org/issued-standards/list-of-standards/ifrs-15](https://www.ifrs.org/issued-standards/list-of-standards/ifrs-15-revenue-from-contracts-with-customers/) | Free with registration |
| **ASC 842** (Leases) | [asc.fasb.org](https://asc.fasb.org/) → search "842" | Free with registration |
| **IFRS 16** (Leases) | [ifrs.org/issued-standards/list-of-standards/ifrs-16](https://www.ifrs.org/issued-standards/list-of-standards/ifrs-16-leases/) | Free with registration |
| **ASC 230** (Statement of Cash Flows) | [asc.fasb.org](https://asc.fasb.org/) → search "230" | Free with registration |
| **IAS 7** (Statement of Cash Flows) | [ifrs.org/issued-standards/list-of-standards/ias-7](https://www.ifrs.org/issued-standards/list-of-standards/ias-7-statement-of-cash-flows/) | Free with registration |
| **SEC Reg S-K Item 303** (MD&A) | [ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.300/section-229.303](https://www.ecfr.gov/current/title-17/chapter-II/part-229/subpart-229.300/section-229.303) | Fully public |
| **UK FRS 102** | [frc.org.uk — FRS 102](https://www.frc.org.uk/library/standards-codes-policy/accounting/uk-and-ireland-accounting-standards/standards-in-issue/frs-102-the-financial-reporting-standard-applicable-in-the-uk-and-republic-of-ireland/) | Fully public |
| **CGMA Finance Business Partner Framework** | [cgma.org/resources/tools/essential-tools/budgeting-forecasting.html](https://www.cgma.org/resources/tools/essential-tools/budgeting-forecasting.html) | Free with registration |
| **AFP Planning, Budgeting and Forecasting Guide** | [afponline.org](https://www.afponline.org/ideas-inspiration/resources/articles/Details/planning-budgeting-forecasting) | Member access / public summaries |
