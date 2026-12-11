# Enacted Rates, ETR Reconciliation and Intraperiod Allocation

Load when: the question involves enacted rates, ETR reconciliation, interim provision or intraperiod allocation.

## Part 6: Enacted vs. Substantively Enacted Tax Rates

### US GAAP — Enacted Rate (ASC 740-10-25-47)

"The enacted tax law is the basis for computing deferred tax." Under US GAAP, only *enacted* law (signed by the relevant executive authority) is the basis — proposed or announced changes have no effect until signed.

**Example**: A US federal rate change passes both chambers of Congress on December 28 but is not signed by the President until January 3. Under ASC 740, the December 31 deferred tax balance uses the *old* rate. The change is recorded in the period that includes January 3.

### IFRS — Substantively Enacted Rate (IAS 12.47)

Deferred taxes are measured using tax rates that "have been enacted or substantively enacted by the end of the reporting period." Substantively enacted means the rate change is essentially a formality — e.g., the bill has passed its final substantive legislative hurdle and awaits only royal assent or a ceremonial signing.

**Example (UK)**: A UK corporation tax rate change passes the third reading in the House of Commons and receives royal assent one week later. Under IAS 12, the rate is substantively enacted once it passes the final legislative stage, which may be before royal assent — depending on UK parliamentary practice. In practice, UK entities often treat royal assent as the substantively enacted date.

### Rate-at-Close Checklist

- [ ] Identify all jurisdictions where deferred taxes exist
- [ ] Verify the enacted (US GAAP) or substantively enacted (IFRS) rate for each jurisdiction as of the balance sheet date
- [ ] Document the specific legislative action (signing date or substantive enactment date)
- [ ] Assess whether any rate changes announced after the balance sheet date qualify as non-adjusting events requiring disclosure (IAS 10.21 / ASC 855-10-50)
- [ ] Recompute deferred taxes at the correct rate and record the income statement effect of any rate change

---

## Part 7: Effective Tax Rate Reconciliation

### Required Reconciliation

**US GAAP**: ASC 740-10-50-12 — public companies must disclose a reconciliation of the reported amount of income tax expense to the amount computed by multiplying pretax income by the applicable statutory rate.

**IFRS**: IAS 12.81(c) — entities must disclose a numerical reconciliation between (i) tax expense and (ii) the product of accounting profit and the applicable tax rate, or between (iii) average effective tax rate and the applicable tax rate.

### Common ETR Reconciliation Line Items

| Line Item | Direction | Explanation |
|---|---|---|
| Income at statutory rate | Base | Pretax income × domestic statutory rate |
| State and local taxes | Usually positive | Net of federal benefit |
| Foreign rate differential | Positive or negative | Tax at foreign statutory rate vs. domestic rate |
| Non-deductible expenses | Positive | Penalties, entertainment, certain M&A costs |
| Tax-exempt income | Negative | Municipal bond interest, qualifying dividends |
| Research and development credits | Negative | §41 R&D credit (US); similar credits elsewhere |
| Return-to-provision adjustments | Positive or negative | Differences between prior-year provision and filed return |
| Valuation allowance movement | Positive or negative | Change in valuation allowance on DTAs |
| Uncertain tax positions | Positive or negative | Net change in UTB reserve |
| Pillar Two top-up taxes | Positive (increase) | Additional current tax for QDMTT / IIR |
| Stock-based compensation | Positive or negative | Excess tax benefit / shortfall on option exercises (ASC 718) |
| GILTI (Global Intangible Low-Tax Income) | Positive | Inclusion under §951A (US MNEs) |
| FDII (Foreign-Derived Intangible Income) | Negative | Deduction under §250 |

### Interim Provision — Estimated Annual ETR Method

**US GAAP (ASC 740-270)**: The estimated annual ETR is applied to ordinary income/loss for the year-to-date period. Discrete items (items that cannot be estimated on an annual basis, such as return-to-provision adjustments) are recorded in the quarter in which they occur.

**IFRS (IAS 34.30(c))**: Apply the estimated annual ETR to pre-tax income at the interim date. Discrete items are recorded in the period in which they arise.

**Common errors in interim provision**:
- Using the jurisdiction-level statutory rate as the estimated ETR rather than computing the entity-level estimated annual ETR
- Failing to exclude jurisdictions with loss positions from the consolidated ETR when they provide no benefit
- Including Pillar Two as a discrete item when it is part of the ordinary annual rate

---

## Part 8: Intraperiod Tax Allocation

**US GAAP (ASC 740-20)**: Income tax expense is allocated among:
- Continuing operations
- Discontinued operations
- Other comprehensive income (OCI)
- Additional paid-in capital (APIC — limited items, e.g., certain employee benefit plans and stock compensation)

The general principle is that items giving rise to tax effects are measured and presented in the same financial statement location as the pretax item. The "backwards tracing" requirement (ASC 740-20-45-7) means that the tax effect of OCI items is recorded in OCI, not in the income tax line in the income statement.

**IFRS (IAS 12.52–12.65)**: Same principle — tax relating to OCI items is recognized in OCI; tax relating to equity transactions is recognized in equity.

---
