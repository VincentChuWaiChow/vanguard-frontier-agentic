# Part 2 — Cost of Capital and WACC

Load when: computing WACC, CAPM, cost of debt or hurdle rates.

## Part 2 — Cost of Capital and WACC

### 2.1 WACC Formula

WACC = (E/V) × r_e + (D/V) × r_d × (1 − t_c)

where:
- E = market value of equity
- D = market value of debt
- V = E + D (enterprise value, excluding cash for levered firms; use total capital)
- r_e = cost of equity
- r_d = pre-tax cost of debt (yield to maturity on outstanding debt)
- t_c = marginal corporate tax rate

**Key assumption: Use market value weights, not book value weights.** Book values reflect historical accounting; market values reflect current economic claims.

### 2.2 Cost of Equity — CAPM

r_e = r_f + β × ERP

where:
- r_f = risk-free rate (typically yield on 10-year government bond in the currency of analysis)
- β = equity beta (levered; from market regression or comparable company analysis)
- ERP = equity risk premium (historical or implied; country-specific for emerging markets)

**Additional adjustments for emerging markets:**

r_e = r_f + β × ERP_US + CRP

where CRP = country risk premium (e.g., Damodaran's sovereign default spread × relative equity market volatility ratio).

**Beta estimation:**
- Regress equity returns against market index (typically 60-month monthly returns)
- Unlever comparable company betas: β_u = β_L / [1 + (1 − t_c) × (D/E)]
- Relever at target capital structure: β_L = β_u × [1 + (1 − t_c) × (D/E)_target]

**Reference sources (public):**
- Damodaran betas by industry: [pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/betas.html](https://pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/betas.html)
- Damodaran country risk premium: [pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/ctryprem.html](https://pages.stern.nyu.edu/~adamodar/New_Home_Page/datafile/ctryprem.html)

### 2.3 Cost of Debt

r_d = yield to maturity on long-term debt (for investment-grade companies)
    = risk-free rate + default spread (for synthetic rating approach)

**After-tax cost of debt:** r_d × (1 − t_c)

**Note on hybrid instruments:** Preferred stock is typically excluded from D and treated as a third capital component: WACC = (E/V) × r_e + (P/V) × r_p + (D/V) × r_d × (1 − t_c).

### 2.4 Hurdle Rates

A hurdle rate is the minimum acceptable return for a specific project, division, or asset class. It equals WACC when the project risk matches the firm's overall risk. Adjustments:

| Project Type | Adjustment to WACC |
|---|---|
| Business-as-usual expansion (same risk as firm) | Use firm WACC |
| Higher-risk project (new market, technology) | WACC + risk premium (2–5% typical) |
| Lower-risk project (regulated utility, cost reduction) | WACC − risk premium |
| Emerging market project | Add CRP to base WACC |
| Leveraged buyout (LBO) | IRR threshold typically 15–25%; sponsor WACC at acquisition leverage |

### 2.5 Adjusted Present Value (APV)

APV = Base NPV (all-equity) + PV(Tax Shields) + PV(Financing Side Effects)

**When to use APV vs. WACC:**
- WACC: constant D/E ratio target (target leverage); simpler
- APV: changing capital structure (LBO, project finance, debt paydown); explicit tax shield modeling preferred
