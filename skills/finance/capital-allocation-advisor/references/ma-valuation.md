# Part 3 — M&A Valuation Methods

Load when: valuing an M&A target or modelling accretion/dilution.

## Part 3 — M&A Valuation Methods

### 3.1 Discounted Cash Flow (DCF)

DCF valuation for M&A targets follows the same structure as project NPV but applied to the standalone enterprise:

EV = Σ [FCFF_t / (1 + WACC)^t] + [TV / (1 + WACC)^n]

FCFF_t = EBIT × (1 − t_c) + D&A − ΔCapEx − ΔNWC

**Terminal value methods:**

| Method | Formula | When to Use |
|---|---|---|
| Gordon Growth Model (GGM) | TV = FCFF_n+1 / (WACC − g) | Stable, mature businesses with predictable growth |
| Exit Multiple | TV = EBITDA_n × EV/EBITDA_exit | Cyclical or high-growth businesses; anchors to market |

**DCF sensitivity factors:** discount rate (±50–100 bps) and terminal growth rate (±50 bps) drive most of the value range.

### 3.2 Trading Comparables (Public Market Multiples)

Select publicly traded peers → compute multiples → apply to target.

**Common multiples:**

| Multiple | Formula | Best Used For |
|---|---|---|
| EV/EBITDA | Enterprise Value / EBITDA | Cross-sector; capital structure-neutral |
| EV/EBIT | Enterprise Value / EBIT | Businesses with significant D&A differences |
| EV/Revenue | Enterprise Value / Revenue | High-growth or negative-EBITDA companies |
| P/E | Price / Earnings per Share | Equity value (not enterprise value) |
| P/B | Price / Book Value | Banks and financial institutions |
| EV/FCF | Enterprise Value / Free Cash Flow | Asset-light; capital allocation focus |

**Adjustment:** Apply a control premium (typically 20–40% in M&A) to public market multiples when valuing a private target or acquiring a public company.

### 3.3 Precedent Transactions

Select prior M&A transactions in the same sector → analyze transaction multiples paid (EV/EBITDA, EV/Revenue, P/E) → apply to target.

**Typically higher than trading comparables** because:
- Control premium already embedded
- Synergy value partially priced into the transaction multiple
- Strategic vs. financial buyer dynamics

**Data sources:** Public M&A disclosures (SEC filings, press releases, deal databases such as Bloomberg, Refinitiv — note these require subscriptions; for public educational analysis, SEC EDGAR filings are publicly available at [sec.gov/cgi-bin/browse-edgar](https://www.sec.gov/cgi-bin/browse-edgar?action=getcurrent)).

### 3.4 Accretion / Dilution Analysis

Accretion/dilution measures whether the acquisition is EPS-accretive (increases acquirer EPS) or EPS-dilutive (decreases acquirer EPS) in Year 1 (and over time).

**Pro forma EPS post-acquisition:**

New EPS = (Acquirer net income + Target net income + Synergies − Amortization of intangibles − After-tax financing cost) / Pro forma diluted shares

**Key drivers:**

| Driver | Accretive Effect | Dilutive Effect |
|---|---|---|
| Synergies | Higher combined earnings | — |
| Intangible amortization | — | Increases D&A, reduces earnings |
| Deal financing (cash vs. stock) | Cash: no share dilution | Stock: EPS dilution if target P/E > acquirer P/E |
| Interest cost on acquisition debt | — | Reduces pre-tax earnings |
| Tax synergies (NOL utilization) | Reduces effective tax rate | — |

**Important:** EPS accretion in Year 1 does not prove value creation. A company can be EPS-accretive and NPV-negative if it overpays. The ROIC > WACC test (Part 4) is the correct value-creation check.

### 3.5 Synergy Analysis

| Synergy Type | Source | Realization Timeline |
|---|---|---|
| Revenue synergies | Cross-sell, geographic expansion, pricing power | 2–4 years; higher execution risk |
| Cost synergies | Overhead reduction, procurement, facilities | 1–3 years; higher certainty |
| Financial synergies | Tax benefits, debt capacity, lower cost of capital | Near-term; depends on structure |

**Advisory note:** Synergy estimates are illustrative. Synergy realization is uncertain; actual results depend on integration execution, cultural fit, and competitive dynamics. Label all synergy estimates as illustrative.
