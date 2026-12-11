# Multi-Jurisdiction Summary and Tax Depreciation Interaction

Load when: comparing jurisdictions or assessing tax depreciation interaction.

## Part 6: Multi-Jurisdiction Summary Table

| Topic | US GAAP | IFRS | German HGB | JGAAP | China CAS | Ind AS |
|---|---|---|---|---|---|---|
| Revaluation model | Not permitted (cost only) | Permitted (IAS 16.29) — OCI | Not permitted (cost only; strict lower of cost or market — §253) | Not permitted | Not permitted (CAS 4 — cost model) | Permitted (Ind AS 16 = IAS 16) |
| Componentisation | Optional | Required (IAS 16.43) | No explicit requirement; practice varies | No explicit requirement | Required under CAS 4 | Required (Ind AS 16.43) |
| Borrowing cost capitalisation | Required (ASC 835-20) | Required (IAS 23.8) | Optional (§255 Abs. 3 HGB) | Required for qualifying assets | Required (CAS 17) | Required (Ind AS 23) |
| Impairment test approach | Two-step: undiscounted recoverability + fair value (ASC 360-10-35) | Single-step: recoverable amount = higher of FVLCTD and VIU (IAS 36) | Strict lower of cost or market (§253 Abs. 3) — write-down mandatory if market value < book | Similar to IFRS in principle | IAS 36 equivalent (CAS 8) | Ind AS 36 = IAS 36 |
| Impairment reversal — PP&E | **NOT permitted** (ASC 360-10-35-21) | **Permitted** (IAS 36.117) | Not permitted for permanent impairment; reversal permitted if temporary (§253 Abs. 5) | Reversal permitted if conditions reverse | Reversal prohibited (CAS 8.17) | Permitted (Ind AS 36.117) |
| Goodwill impairment reversal | **NOT permitted** (ASC 350-20-35-16) | **NOT permitted** (IAS 36.124) | Not permitted | Not permitted | Not permitted | Not permitted (Ind AS 36.124) |
| R&D capitalisation | Expense all (ASC 730) — software exceptions | Research: expense; Development: capitalise when 6 criteria met (IAS 38.57) | Development: optional capitalisation (§248 Abs. 2 HGB) | Development deferral allowed | Research: expense; Development: IAS 38-equivalent criteria (CAS 6) | Development: capitalise (Ind AS 38.57 = IAS 38) |
| Goodwill NCI method | Full goodwill only | Choice: full or partial goodwill (IFRS 3) | Proportionate / partial goodwill typical | Proportionate | Full consolidation; proportionate goodwill typical | Choice: full or partial (Ind AS 103 = IFRS 3) |
| GWG immediate expensing | Section 179 / bonus depreciation (tax; no book equivalent) | No equivalent | ≤€800 (§6 Abs. 2 EStG) | Special depreciation allowances | Accelerated depreciation for qualifying assets | No equivalent |

---


## Part 7: Tax Depreciation Interaction

### Book vs. Tax Basis Differences — Deferred Tax

Differences between carrying amount of PP&E for financial reporting purposes and its tax base generate deferred tax assets or liabilities:

```
Temporary difference = Carrying amount − Tax base

Taxable temporary difference → Deferred Tax Liability (DTL)
  (book value > tax base: asset depreciated faster for tax → tax base < book)

Deductible temporary difference → Deferred Tax Asset (DTA)
  (tax value > book: tax base > book; rare for PP&E but can arise for impaired assets)
```

**US GAAP (ASC 740)**: Deferred tax calculated using **enacted** tax rates at the balance sheet date.
**IFRS (IAS 12)**: Deferred tax calculated using **substantively enacted** rates.

### US Tax Depreciation

**Section 179 (26 U.S.C. §179)**: Allows immediate expensing of qualifying business property in the year of purchase up to an annual limit ($1,220,000 for 2024; indexed for inflation; phase-out begins when property placed in service exceeds $3,050,000 for 2024).

**Bonus depreciation (26 U.S.C. §168(k))**: Additional first-year depreciation allowance for qualifying property. Phase-down schedule:
- 2023: 80%
- 2024: 60%
- 2025: 40%
- 2026: 20%
- 2027 and after: 0% (unless legislatively extended)

Both Section 179 and bonus depreciation create timing differences vs. GAAP book depreciation → deferred tax liability on the balance sheet.

### UK Capital Allowances

UK tax depreciation is based on **capital allowances** rather than accounting depreciation:
- **Annual Investment Allowance (AIA)**: 100% first-year deduction on qualifying plant and machinery, up to £1,000,000 per year.
- **Writing Down Allowance (WDA)**: 18% (main rate pool) or 6% (special rate pool — integral features, long-life assets) per year on a reducing balance basis.
- **Full Expensing (April 2023 onwards)**: 100% first-year allowance for qualifying main rate plant and machinery.

### Germany — AfA Tables

The German BMF (Bundesministerium der Finanzen) publishes AfA (Absetzung für Abnutzung) depreciation tables defining standard useful lives for categories of assets. These are used for both tax (EStG §7) and HGB accounts for unlisted entities.

**Key AfA rates (2023 table examples):**
- Office furniture: 13 years
- PCs and servers: 3 years (revised 2021 — previously 3 years, confirmed)
- Industrial machinery: varies by industry (typically 8–15 years)
- Buildings (commercial): 33 years (3% straight-line) or 2%/2.5% for older buildings

**Declining balance option (§7 Abs. 2 EStG)**: Temporarily reintroduced for assets acquired 2020–2022 at 2.5× the straight-line rate, max 25% per year. Check current legislative status for more recent acquisitions.

### Japan — Special Depreciation Allowances

JGAAP allows accelerated depreciation (tokubetsu shōkyaku — 特別償却) under the Special Taxation Measures Law (Sōzei Tokubetsu Sochihō) for qualifying investments:
- Specific industries and qualifying productive assets.
- Typically 30–50% additional depreciation in the first year.
- Creates book-tax timing differences generating deferred tax under JGAAP.

---
