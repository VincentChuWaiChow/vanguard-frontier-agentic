# Pillar Two GloBE Rules

Load when: GloBE scope, charging rules, ETR computation, safe harbors or income adjustments are in scope.

## Part 5 — OECD Pillar Two GloBE Rules

### 5.1 Scope and Effective Date

- **Threshold:** MNE groups with consolidated revenue ≥ **€750 million** in at least 2 of the preceding 4 years
- **Effective dates:** FY2024 (EU Member States per Directive 2022/2523; UK, Japan, Korea, Australia, Switzerland, and others); US has not enacted domestic GloBE legislation as of 2026
- **Excluded entities:** Government entities, international organizations, non-profit organizations, pension funds, investment funds as UPEs, real estate investment vehicles as UPEs, and their wholly-owned holding companies (GloBE Model Rules Art. 1.5)

### 5.2 Charging Rules

| Rule | Level | Trigger | Rate |
|---|---|---|---|
| **Income Inclusion Rule (IIR)** | Parent level (UPE, then intermediate) | Low-taxed constituent entity income below 15% ETR | Top-up tax collected at parent level |
| **Undertaxed Profits Rule (UTPR)** | Subsidiary/PE level | Backstop when IIR not collected (e.g., US parent not subject to IIR) | Top-up tax allocated by formula to UTPR jurisdictions |
| **Qualified Domestic Minimum Top-Up Tax (QDMTT)** | Source jurisdiction | Domestic implementation; QDMTT collected locally before IIR/UTPR applies | Counts as covered tax; QDMTT safe harbor available |

### 5.3 GloBE ETR Computation

**ETR = Adjusted Covered Taxes / GloBE Income (per jurisdiction)**

**Step 1 — GloBE Income:**
- Start from financial accounting net income/loss per jurisdiction
- Apply GloBE adjustments: add-backs for stock-based compensation (election available), dividends excluded, certain gains, timing differences (5-year recapture rule for deferred taxes)

**Step 2 — Adjusted Covered Taxes:**
- Start from current tax expense per jurisdiction
- Exclude uncertain tax positions and taxes on excluded dividends
- Add deferred tax adjustments (recaptured within 5 years)
- Exclude taxes attributable to excluded income

**Step 3 — Substance-Based Income Exclusion (SBIE):**
- **Payroll carve-out:** 5% of eligible payroll costs (transitional: 9.8% in 2024 → declining to 5% by 2033)
- **Tangible asset carve-out:** 5% of carrying value of eligible tangible assets (transitional: 7.8% in 2024 → declining to 5% by 2033)
- SBIE reduces GloBE income before ETR test; reduces top-up tax exposure

**Step 4 — Top-Up Tax:**
- Top-up tax percentage = 15% − ETR (floored at zero)
- Top-up tax = top-up tax percentage × (GloBE income − SBIE)

### 5.4 Safe Harbors

| Safe Harbor | Condition | Effect |
|---|---|---|
| **Transitional CbCR safe harbor** | Jurisdiction meets one of: (a) de minimis (revenue < €10M and profit < €1M); (b) simplified ETR ≥ 15% (2024–2026), ≥ 16% (2027), ≥ 17% (2028); (c) routine profits (GloBE income ≤ SBIE) | No GloBE top-up tax for that jurisdiction in the transitional period |
| **QDMTT safe harbor** | Jurisdiction has enacted a QDMTT that meets OECD agreed standards | IIR/UTPR top-up tax set to zero; local QDMTT collected instead |
| **Permanent de minimis** | Revenue < €10M AND profit < €1M per jurisdiction | Excluded from GloBE calculation permanently |

### 5.5 GloBE Income Adjustments — Key Items

| Adjustment | Direction | Basis |
|---|---|---|
| Stock-based compensation (SBC) | Add-back (reduce GloBE income) if election made | Election to use tax deduction amount rather than IFRS/GAAP expense |
| Dividends from ownership interests ≥ 10% | Exclude from GloBE income | Participation exemption logic |
| Gain/loss on disposal of shares (≥ 10% ownership) | Exclude from GloBE income | Participation exemption |
| Policy disallowed expenses (fines, bribes) | Add back to GloBE income | Cannot reduce GloBE income |
| Asymmetric FX gains/losses | Adjust to match covered taxes currency | Avoid ETR distortion |
