# Part 3 — Debt Instruments

Load when: comparing debt instruments or benchmark rate transition.

## Part 3 — Debt Instruments

### 3.1 Instrument Taxonomy

| Instrument | Seniority | Security | Typical Pricing | Typical Use |
|---|---|---|---|---|
| **Revolving Credit Facility (RCF)** | Senior secured | 1st lien | SOFR/EURIBOR + 150–300 bps | Working capital; liquidity backstop |
| **Term Loan A (TLA)** | Senior secured | 1st lien | SOFR + 150–300 bps; amortizing | Bank market; investment grade and leveraged |
| **Term Loan B (TLB)** | Senior secured | 1st lien | SOFR + 250–500 bps; 1% annual amortization | Institutional/CLO market; leveraged buyouts |
| **Senior Secured Notes (SSN)** | Senior secured | 1st or 2nd lien | Fixed coupon; 5–10 year | Bond market; LBO financing |
| **Senior Unsecured Notes** | Senior unsecured | None | Fixed coupon; 5–10 year | Investment grade bond market |
| **High Yield (HY) Bonds** | Senior unsecured / subordinated | None | Fixed coupon 200–600 bps above UST | Sub-IG corporate bond market |
| **Convertible Notes** | Senior unsecured | None | Below-market coupon; conversion premium 20–40% | Equity-linked; low cash interest cost |
| **Mezzanine / PIK** | Junior subordinated | None or 2nd lien | Cash + PIK; 10–15% all-in | LBO; bridge financing |
| **Unitranche** | Single-class | 1st lien | Blended rate 400–700 bps over SOFR | Mid-market; simplified structure |
| **Second Lien** | Junior secured | 2nd lien | SOFR + 500–800 bps | Leveraged; bridge to HY bonds |

### 3.2 Bank vs. Bond Market Comparison

| Feature | Syndicated Bank Loan | High Yield Bond |
|---|---|---|
| **Disclosure** | Private; credit agreement negotiated | Public SEC-registered (S-11) or 144A with registration rights |
| **Voting/amendment** | Required lender consent (majority or supermajority) | Indenture trustee; bondholder consent via consent solicitation |
| **Repayment** | Prepayable at par (subject to call protection in TLB) | Non-call period (NC2 to NC5); make-whole call; call schedule |
| **Maintenance covenants** | Common (leverage, DSCR, coverage) | Incurrence-only in HY bonds |
| **Flexibility** | More amendable; relationship-based | Less flexible post-issuance |
| **Rate** | Floating (SOFR/EURIBOR-linked) | Fixed |
| **Tenor** | 3–7 years (bank); 5–7 years (TLB) | 5–10 years |
| **Minimum size** | No minimum; smaller deals feasible | Typically ≥$200M for HY |

### 3.3 Benchmark Rate Transition

LIBOR ceased publication for USD (June 30, 2023) and all remaining currencies. Replacement benchmarks:

| Currency | Replacement | Notes |
|---|---|---|
| **USD** | SOFR (Secured Overnight Financing Rate) | CME Term SOFR widely used for term loan pricing |
| **EUR** | €STR (Euro Short-Term Rate) / EURIBOR retained | EURIBOR not discontinued; €STR for derivative fallbacks |
| **GBP** | SONIA (Sterling Overnight Index Average) | SONIA compounded in arrears |
| **JPY** | TONA (Tokyo Overnight Average Rate) | |
| **CHF** | SARON (Swiss Average Rate Overnight) | |

**Credit Spread Adjustment (CSA):** 11.448 bps (1-month SOFR), 26.161 bps (3-month), 42.826 bps (6-month) — ARRC/ISDA recommended spreads for hardwired fallbacks.
