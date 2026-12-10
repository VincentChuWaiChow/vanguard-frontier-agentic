# Framework, Deferred Taxes and Valuation Allowance

Load when: the question involves ASC 740 vs IAS 12 differences, deferred taxes or valuation allowance.

## Part 1: ASC 740 vs. IAS 12 — Core Framework Comparison

### Scope and Recognition

| Area | US GAAP (ASC 740) | IFRS (IAS 12) |
|---|---|---|
| Standard scope | All income taxes imposed by domestic or foreign jurisdictions | All income taxes (domestic and foreign), including withholding taxes on distributions to the reporting entity |
| Asset recognition threshold | All deferred tax assets recognized; reduce by **valuation allowance** if more likely than not (>50%) that some or all will not be realized (ASC 740-10-30-5) | Recognize deferred tax asset only to the extent it is **probable** (generally interpreted as >50%; aligned in practice) that sufficient future taxable profit will be available (IAS 12.24) |
| Deferred tax liability recognition | Recognize for all taxable temporary differences except the initial recognition exception (IAS 12 equivalent) and inside basis difference in investments under APB 23 / ASC 740-30 | Recognize for all taxable temporary differences except: (a) initial recognition of goodwill; (b) initial recognition exception (assets/liabilities where neither taxable profit nor accounting profit affected) |
| Rate used | **Enacted** rate at balance sheet date (ASC 740-10-25-47) — rate signed into law | **Substantively enacted** rate (IAS 12.47) — rate virtually certain to be enacted (e.g., passed by parliament awaiting royal assent) |
| Measurement | Tax basis × enacted rate; no discounting permitted | Tax basis × substantively enacted rate; no discounting permitted |

**Key divergence — Rate**: Under US GAAP, a tax rate change affects deferred taxes only when the legislation is *signed into law*. Under IFRS, the rate change affects deferred taxes once *substantively enacted* — which can be earlier (e.g., a budget announcement in the UK Parliament). This frequently results in timing differences in the provision between GAAP and IFRS preparers facing the same legislative cycle.

### Temporary vs. Permanent Differences

**Temporary difference** — difference between the tax basis of an asset or liability and its carrying amount that will reverse in future periods, giving rise to future taxable or deductible amounts.

**Permanent difference** — difference between book income and taxable income that will never reverse (e.g., non-deductible penalties, tax-exempt municipal bond interest).

| Difference Type | Deferred Tax Created? | US GAAP Citation | IFRS Citation |
|---|---|---|---|
| Taxable temporary difference (will increase taxable income when it reverses) | **Yes — deferred tax liability** | ASC 740-10-25-20 | IAS 12.15 |
| Deductible temporary difference (will decrease taxable income when it reverses) | **Yes — deferred tax asset** (subject to VA under ASC 740 / probable threshold under IAS 12) | ASC 740-10-25-5 | IAS 12.24 |
| Permanent difference | **No** | ASC 740-10-20 (definition) | IAS 12.22 (temporary difference definition excludes permanents) |

Common temporary differences:

| Item | Tax Treatment | Book Treatment | Creates |
|---|---|---|---|
| Accelerated depreciation / MACRS | Larger deduction in early years | Straight-line | **Taxable temp diff → DTL** |
| Net operating loss (NOL) carryforward | Future deduction | No book impact | **Deductible temp diff → DTA** |
| Warranty reserves | Deductible only when paid | Accrued when incurred | **Deductible temp diff → DTA** |
| Deferred revenue | Taxed when received | Recognized over time | **Deductible temp diff → DTA** |
| Goodwill amortization (US tax — §197) | 15-year straight-line deduction | Not amortized (GAAP) / amortized (IFRS 3 private) | **Taxable temp diff → DTL** |
| Unrealized gains on trading securities | Mark-to-market (some jurisdictions) or realized basis | Fair value through P&L | Varies by jurisdiction |

---

## Part 2: Deferred Tax Assets and Liabilities

### Recognition and Measurement

**Step 1 — Identify temporary differences**: Compare tax basis to book carrying amount for each asset and liability.

**Step 2 — Calculate gross deferred tax**: Multiply temporary difference by the applicable enacted (US GAAP) or substantively enacted (IFRS) statutory tax rate.

**Step 3 — Assess valuation allowance (US GAAP) / probable realization (IFRS)**: See Part 3.

**Step 4 — Classify**: Under ASC 740-10-45-4 (post-ASU 2015-17), all deferred taxes are classified as **non-current**. Under IAS 12.70, deferred tax assets and liabilities are always non-current.

**Step 5 — Net**: Net deferred tax assets and liabilities by jurisdiction (same tax authority), consistent with the right of offset (ASC 740-10-45-6; IAS 12.74).

### Initial Recognition Exception

Both US GAAP and IFRS have an "initial recognition exception" preventing recognition of a deferred tax liability (or asset) for temporary differences arising at initial recognition of an asset or liability in a transaction that:
- Is not a business combination; and
- At the time of the transaction, affects neither accounting profit nor taxable profit.

US GAAP: ASC 740-10-25-51.
IFRS: IAS 12.15(b) (DTL) and IAS 12.24(c) (DTA).

### Investment in Subsidiaries — Inside Basis Differences

**US GAAP**: ASC 740-30 (formerly APB 23) — a DTL for outside basis differences in subsidiaries is not recognized if the investor asserts it is able to control the timing of the reversal and it is probable the difference will not reverse in the foreseeable future (**indefinite reinvestment assertion**).

**IFRS**: IAS 12.39 — a DTL for taxable temporary differences related to investments in subsidiaries, branches, associates, and JVs is not recognized if the parent is able to control the timing and it is probable the temporary difference will not reverse in the foreseeable future. IAS 12.44 contains the equivalent for deductible temporary differences.

**Key practical note**: If the indefinite reinvestment assertion is reversed (e.g., because a subsidiary will be sold), the previously unrecognized DTL must be recognized immediately. Under US GAAP, entities must also now consider the GILTI and FDII regimes when asserting APB 23.

---

## Part 3: Valuation Allowance (US GAAP) and Probable Realization (IFRS)

### US GAAP — Valuation Allowance (ASC 740-10-30-5)

A valuation allowance is required when it is **more likely than not** (probability >50%) that some or all of a deferred tax asset will not be realized.

**Positive evidence** (suggests realization is likely — ASC 740-10-30-17 through 30-24):
- Existing contracts or firm sales backlogs that will produce taxable income
- Excess of appreciated asset value over tax basis (indicating taxable gains available)
- Taxable income in prior carryback years
- History of ordinary income

**Negative evidence** (suggests valuation allowance needed):
- Cumulative losses in recent years (a significant piece of objective negative evidence per ASC 740-10-30-21)
- Losses expected in early carryforward years
- Unsettled circumstances that, if unfavorably resolved, would adversely affect operations in the future
- Brief carryforward or carryback period that limits use

**Four sources of taxable income** (ASC 740-10-30-18):
1. Taxable income in prior carryback years
2. Future reversals of existing taxable temporary differences
3. Tax planning strategies
4. Future taxable income exclusive of reversing temporary differences and carryforwards

All four sources must be evaluated. Scheduling of deferred tax reversals is required when reversals of taxable temporary differences are relied upon.

### IFRS — Probable Realization (IAS 12.28–12.31)

Recognize a deferred tax asset to the extent that it is probable sufficient future taxable profit will be available.

When an entity has a history of recent losses, IAS 12.35 requires convincing evidence that sufficient future taxable profit will be generated.

**Sources of taxable income (IAS 12.29)**:
- Future reversals of taxable temporary differences
- Tax planning opportunities
- Probable future taxable profits

---
