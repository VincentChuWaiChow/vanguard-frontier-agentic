# Part 7 — WACC Optimization and Capital Structure Efficiency

Load when: optimizing WACC or the debt tax shield trade-off.

## Part 7 — WACC Optimization and Capital Structure Efficiency

### 7.1 WACC Formula

**WACC = (E/V) × r_E + (D/V) × r_D × (1 − τ)**

Where:
- E = Market value of equity; D = Market value of debt; V = E + D
- r_E = Cost of equity (CAPM: r_f + β × ERP)
- r_D = Pre-tax cost of debt (YTM on outstanding debt)
- τ = Marginal corporate tax rate

### 7.2 Cost of Equity — CAPM Parameters

| Parameter | Description | Estimation Notes |
|---|---|---|
| **r_f** | Risk-free rate | 10-year government bond yield; use currency-consistent benchmark |
| **β (levered)** | Equity beta; measure of systematic risk | Historical regression (60M monthly returns); 5-year weekly; consensus sources (Bloomberg, Damodaran) |
| **β (unlevered)** | Asset beta; strip financial leverage | β_U = β_L / [1 + (1−τ) × D/E] |
| **ERP** | Equity risk premium | Damodaran implied ERP; survey-based (Fernandez); historical 5–6% for US; country risk premium added for EM |
| **Size premium** | Small-cap additional return | CRSP/Duff & Phelps deciles; typically 0–3% depending on market cap |
| **Country risk premium** | Sovereign default spread × volatility adjustment | Damodaran country CRP methodology |

### 7.3 Debt Tax Shield vs. Distress Cost Trade-Off

| Factor | Effect on Optimal Leverage |
|---|---|
| **Higher marginal tax rate** | Increases value of debt tax shield → higher optimal leverage |
| **Higher non-debt tax shields** (depreciation, NOLs) | Reduce incremental value of interest deduction → lower optimal leverage |
| **Higher asset tangibility** | Better collateral → lower distress costs → higher optimal leverage |
| **Higher asset specificity / intangibles** | Lower recovery in distress → higher distress costs → lower optimal leverage |
| **Higher EBITDA volatility** | Greater probability of distress → lower optimal leverage |
| **Higher growth options** | Under-investment problem more severe; distress destroys option value → lower optimal leverage |

### 7.4 Capital Structure by Industry (Illustrative)

| Sector | Typical Net Leverage | Rationale |
|---|---|---|
| **Utilities / Regulated** | 4–6× net debt/EBITDA | Stable, contracted cash flows; regulatory asset base supports high leverage |
| **Infrastructure / Toll Roads** | 6–10× project-level | Long-dated concession; predictable traffic/revenue |
| **Technology (mature)** | 0–1× | Asset-light; high growth optionality; large cash balances |
| **Pharmaceuticals** | 1–3× | IP-driven cash flows; patent cliff risk limits leverage |
| **Consumer Staples** | 1–3× | Stable cash flows; M&A-driven spikes |
| **Retail** | 1–3× (excl. leases) | Operating leverage; cyclicality |
| **Leveraged Buyouts (LBO)** | 5–7× at entry | Acquisition-driven; deleveraging through FCF |
| **Real Estate (REIT)** | 35–45% LTV | NAV-based; interest coverage key; regulatory REIT rules |
