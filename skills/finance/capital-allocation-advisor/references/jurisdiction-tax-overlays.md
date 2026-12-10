# Part 6 — Jurisdictional and Tax Overlays

Load when: applying tax rates, withholding tax or thin-capitalization rules by jurisdiction.

## Part 6 — Jurisdictional and Tax Overlays

### 6.1 Corporate Tax Rates (Current — Verify Before Use)

| Jurisdiction | Corporate Tax Rate | Notes |
|---|---|---|
| **United States** | 21% (federal) | State taxes add 0–12%; effective combined rate ~25–27% for most corporations. TCJA 2017. |
| **Eurozone (Germany)** | ~30% | ~15% corporate income tax + ~15% trade tax (Gewerbesteuer) + solidarity surcharge (5.5% of corporate tax) |
| **Eurozone (France)** | 25% | Standard rate since 2022 (down from 33.3% in prior years) |
| **United Kingdom** | 25% | Increased from 19% effective April 1, 2023; small profits rate 19% for profits < £50,000 |
| **Japan** | ~30–34% effective | National corporate tax ~23.2% + local enterprise tax + local corporate tax |
| **China** | 25% | Standard rate; high-tech enterprise preferential rate 15% |
| **India** | 22% (domestic; existing companies, base) + surcharge + cess = ~25.17% effective | New manufacturing companies: 15% + surcharge + cess. Minimum alternate tax (MAT) 15% applies to book income |
| **Australia** | 30% | Small business: 25% (aggregated turnover < AUD 50M) |

**Source:** OECD Tax Policy Analysis — [oecd.org/tax/tax-policy/](https://www.oecd.org/tax/tax-policy/) (public)

### 6.2 Withholding Tax on Dividends and Buybacks

| Country | Dividend WHT (domestic) | Treaty-Reduced (example) | Notes on Buybacks |
|---|---|---|---|
| **United States** | 30% (non-resident; non-treaty) | 5–15% (most tax treaties for ≥ 10% corporate shareholder) | Share buybacks: 1% excise tax on corporation; capital gain to seller at treaty capital gains rate |
| **Germany** | 25% + solidarity surcharge = 26.375% | 5% (EU P-S Directive for EU parent; 5–15% for non-EU treaty) | Buybacks treated as capital gain to shareholder |
| **United Kingdom** | 0% (no dividend WHT under UK domestic law) | N/A | Buybacks: capital gain to seller |
| **Japan** | 20.42% | 5% (US-Japan treaty; ≥ 10% direct shareholding) | Buybacks: treated as dividend to the extent of retained earnings in some cases |
| **China** | 10% | 5% (where treaty specifies ≥ 25% direct shareholding, e.g., China-HK tax arrangement) | Buybacks treated as deemed dividend for WHT purposes |
| **India** | Distribution tax abolished (Finance Act 2020); taxed in shareholder's hands at applicable rate | Treaty rates apply to non-resident shareholders | Buybacks subject to buyback tax (Section 115QA: 20% on distributed income) |
| **Australia** | 30% (unfranked); 0% (fully franked — imputation credit offsets) | 5–15% per treaty | Buybacks: complex franking / capital gain treatment |

### 6.3 Thin Capitalization Rules

| Jurisdiction | Rule | Limit |
|---|---|---|
| **United States** | IRC §163(j) (TCJA 2017) — Business Interest Expense Limitation | Interest deduction limited to 30% of Adjusted Taxable Income (ATI); unused capacity carries forward |
| **Germany** | Zinsschranke (Interest Barrier) | Interest deduction limited to 30% of EBITDA (tax-adjusted); de minimis €3M; escape if standalone or equity ratio test met |
| **United Kingdom** | Corporate Interest Restriction (Finance Act 2017) | Interest deduction limited to 30% of UK EBITDA; group ratio rule available; de minimis £2M |
| **Japan** | Earnings stripping rules | 20% of EBITDA for related-party net interest expenses exceeding JPY 20M |
| **China** | Related-party debt-to-equity ratio: 5:1 (financial institutions); 2:1 (others) | Interest on excess related-party debt non-deductible |
| **India** | GAAR (Finance Act 2013) and arm's-length interest rate cap | Transfer pricing rules apply to IC interest; thin-cap rules primarily via TP |
| **Australia** | Div. 820 ITAA 1997 | Arm's-length debt test or safe-harbor (varies by entity type) |

**OECD BEPS Action 4:** Recommends 10–30% EBITDA interest limitation rule as best practice. Most G20 countries have implemented variations of this approach.

**Official source:** [oecd.org/tax/beps/beps-actions/action4/](https://www.oecd.org/tax/beps/beps-actions/action4/) (public)

### 6.4 Glossary of After-Tax Return Concepts

| Term | Definition |
|---|---|
| **Pre-tax IRR** | IRR computed on pre-tax cash flows; does not reflect actual after-tax economics |
| **After-tax IRR** | IRR on after-tax cash flows (net of corporate tax, WHT, and financing costs); the correct metric for capital allocation decisions |
| **After-tax WACC** | WACC using after-tax cost of debt: r_d × (1 − t_c); standard approach |
| **Effective tax rate (ETR)** | Income tax expense / Pre-tax accounting income; may differ materially from statutory rate due to deferred taxes, credits, COGS, and jurisdictional mix |
| **Marginal tax rate** | The tax rate applicable to the next dollar of income in the relevant jurisdiction; use for WACC and capital budgeting (not ETR) |
