# Award Classification and Stock Option Fair Value

Load when: classifying an award or measuring stock option fair value.

## Part 1: Award Classification — ASC 718 / IFRS 2

### Equity-Classified vs. Liability-Classified Awards

| Criterion | Equity-Classified | Liability-Classified |
|---|---|---|
| Settlement | Fixed number of shares | Cash or variable number of shares |
| Cash settlement feature | Absent | Present (e.g., SARs settled in cash) |
| Indexed to own equity | Yes — no cash alternative | No — or indexed to something other than own shares |
| Key standard | ASC 718-10-25-5 / IFRS 2.8 | ASC 718-10-25-6 / IFRS 2.34 |

**Liability-classified awards** must be remeasured at fair value each reporting date until settlement. The cumulative mark-to-market is recognised in P&L.

**Modification from equity to liability** (e.g., adding a cash settlement feature): Re-measure the award at modification date fair value; any excess over grant-date fair value is recognised immediately if the modification increases fair value, or is deferred if it does not.

### Employee vs. Non-Employee Awards

| Treatment | US GAAP | IFRS 2 |
|---|---|---|
| Employee (and similar service providers) | ASC 718-10 — measure at grant date fair value | IFRS 2.10 — measure at grant date fair value of equity instrument |
| Non-employee (post-ASU 2018-07) | ASC 718 applied to non-employees; grant date is the date on which performance commitment exists | IFRS 2.12 — measured at fair value of goods/services received; equity FV used only if goods/services FV cannot be estimated |
| Key note | ASU 2018-07 aligned non-employee treatment largely with employee treatment for US GAAP | IFRS 2 non-employee measurement has always been goods/services-first |

---


## Part 2: Stock Options — Fair Value Measurement

### Valuation Models

| Model | Use Case | Key Requirements |
|---|---|---|
| Black-Scholes | Plain-vanilla options with service conditions only; no path dependency | Expected term, volatility, risk-free rate, dividend yield |
| Binomial / Lattice | Where early exercise is expected to vary; can model suboptimal exercise; options with performance conditions | Lattice of stock prices across time steps; exercise boundary calibration |
| Monte Carlo | Market conditions (TSR-based, share price hurdles); path-dependent features | Simulates thousands of price paths; outputs expected payout under the condition |

Source: ASC 718-10-55-11; IFRS 2.B5–B6; SEC SAB Topic 14.D

### Valuation Model Inputs

| Input | ASC 718 Guidance | IFRS 2 Guidance |
|---|---|---|
| Expected term | SAB Topic 14.D: simplified method = (vesting period + contractual term) ÷ 2 for plain-vanilla options; otherwise based on historical exercise data | IFRS 2.B6: based on expected early exercise behaviour; consider vesting period and contractual life |
| Volatility | Historical volatility over a period equal to expected term; implied volatility from traded options if available; peer group volatility for newly public companies (SAB Topic 14.D.1) | IFRS 2.B7: same considerations |
| Risk-free rate | US Treasury zero-coupon rate for a term equal to expected term at grant date | Government bond yield for a term equal to expected term |
| Dividend yield | Expected dividends during expected term; adjust for declared but not yet paid dividends | Same |

---
