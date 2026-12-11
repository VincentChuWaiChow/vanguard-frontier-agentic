# Part 2 — Leverage and Credit Metrics

Load when: computing leverage or credit metrics and EBITDA adjustments.

## Part 2 — Leverage and Credit Metrics

### 2.1 Core Credit Metrics

| Metric | Formula | Typical Thresholds |
|---|---|---|
| **Total Leverage** | Total Debt / EBITDA | Investment grade: <2.5×; BB: 2.5–4.5×; B: 4.5–7×; CCC: >7× |
| **Net Leverage** | (Total Debt − Cash) / EBITDA | Often used in HY covenant definitions |
| **Senior Secured Leverage** | Senior Secured Debt / EBITDA | Relevant for 1st-lien covenant tests |
| **Interest Coverage (EBITDA)** | EBITDA / Interest Expense | IG: >8×; BB: 3–6×; B: 1.5–3×; CCC: <1.5× |
| **Interest Coverage (EBIT)** | EBIT / Interest Expense | More conservative; EBIT excludes D&A |
| **DSCR** | (EBITDA − Capex − Tax − Working Capital) / Debt Service | Project finance: typically ≥1.20× minimum; 1.40× target |
| **Fixed Charge Coverage** | (EBITDA − Capex) / (Interest + Scheduled Principal) | Maintenance covenant common in bank credit agreements |
| **Debt / Total Capital** | Total Debt / (Total Debt + Equity) | IG threshold often <40–50% |
| **FFO / Debt** | Funds from Operations / Total Debt | S&P credit metric; FFO = EBITDA − Interest − Tax |

### 2.2 EBITDA Adjustments and Addbacks

Credit agreements and rating agency analyses typically allow EBITDA adjustments. Key addbacks (and risks):

| Addback Type | Rationale | Analytical Risk |
|---|---|---|
| **Non-recurring charges** | Restructuring, M&A costs, one-time items | Recurrence risk; "recurring non-recurring" charges inflate adjusted EBITDA |
| **Run-rate synergies** | Pro-forma for completed acquisitions | Realization uncertainty; time horizon |
| **Stock-based compensation** | Non-cash charge | Dilution impact; cash settlement risk |
| **Lease expense (pre-IFRS 16)** | EBITDAR analysis when significant operating leases | Ignores lease liabilities under ASC 842 / IFRS 16 |
| **LTM vs. NTM EBITDA** | Trailing vs. forward-looking | Forward EBITDA introduces forecast risk |

**Advisory:** Rating agencies (S&P, Moody's, Fitch) use their own adjusted EBITDA methodologies that may differ materially from credit agreement definitions. Verify the applicable definition in each context.

### 2.3 IFRS 16 / ASC 842 Impact on Credit Metrics

Under IFRS 16 and ASC 842, most operating leases are capitalized onto the balance sheet as right-of-use (ROU) assets and lease liabilities. Impact on credit metrics:

| Metric | Pre-IFRS 16 / ASC 842 | Post-IFRS 16 / ASC 842 |
|---|---|---|
| **Debt** | Excludes operating lease obligations | Includes lease liabilities → higher reported debt |
| **EBITDA** | Includes full operating lease expense | Excludes lease expense (replaced by D&A + interest) → higher EBITDA |
| **Net Leverage** | Lower reported (off-balance-sheet) | Higher numerator (lease liabilities) but higher denominator (EBITDA) |
| **Interest Coverage** | Lease expense above EBIT line | Interest on lease liability in interest expense; EBITDA excludes full lease cost |

**Comparability:** S&P and Moody's capitalize operating leases in their adjusted metrics regardless of accounting standard — use 8× rent multiple for long-term leases. Many credit agreements exclude IFRS 16 / ASC 842 lease liabilities from "financial indebtedness" definitions.
