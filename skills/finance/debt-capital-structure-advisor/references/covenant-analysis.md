# Part 4 — Covenant Analysis

Load when: analysing covenants, DSCR, baskets or headroom.

## Part 4 — Covenant Analysis

### 4.1 Maintenance vs. Incurrence Covenants

| Type | Definition | Market | Test Frequency |
|---|---|---|---|
| **Maintenance covenant** | Must satisfy ratio at each test date regardless of action | Bank credit agreements | Quarterly (or semi-annually) |
| **Incurrence covenant** | Must satisfy ratio only when taking a specified action (e.g., incurring additional debt, making acquisitions, paying dividends) | High yield bond indentures | Event-triggered |

**Investment grade vs. leveraged:** Investment grade revolvers typically have one maintenance covenant (leverage or interest coverage) or are covenant-lite. Leveraged credit agreements may be covenant-lite (incurrence only) for TLBs; TLAs typically retain maintenance covenants.

### 4.2 Common Covenant Types

**Financial maintenance covenants:**

| Covenant | Typical Definition | Purpose |
|---|---|---|
| **Maximum Total Net Leverage** | Net Debt / Consolidated EBITDA ≤ X.Xx | Core lever for debt capacity monitoring |
| **Maximum Senior Secured Leverage** | Senior Secured Debt / EBITDA ≤ X.Xx | First-lien specific; protect senior lenders |
| **Minimum Interest Coverage** | EBITDA / Cash Interest ≥ X.Xx | Cash interest serviceability |
| **Minimum Fixed Charge Coverage** | (EBITDA − Capex − Cash Taxes) / Fixed Charges ≥ 1.00–1.10× | Cash flow after maintenance capex |
| **Minimum DSCR** | CFADS / Debt Service ≥ 1.20× | Project finance; infrastructure |
| **Maximum Capex** | Annual capital expenditure ≤ $X | Preserve cash for debt service |

**Negative covenants (incurrence):**

- **Debt basket:** Permitted additional indebtedness (fixed + ratio-based)
- **Lien basket:** Permitted additional security interests (gratis liens, specified liens)
- **Restricted payments basket:** Dividends, share buybacks, restricted junior payments — often subject to ratio test + builder basket
- **Investment basket:** Permitted acquisitions and investments
- **Asset sale basket:** Permitted disposals; excess proceeds reinvestment requirement
- **Affiliate transactions:** Arms-length requirement; fairness opinion thresholds

### 4.3 DSCR Analysis Framework

**Debt Service Coverage Ratio (Project Finance):**

DSCR = Cash Flow Available for Debt Service (CFADS) / Debt Service

**CFADS = Revenue − Operating Costs − Tax − Changes in Working Capital − Maintenance Capex**

| DSCR Threshold | Interpretation |
|---|---|
| **≥ 1.40×** | Comfortable; typical project finance target case |
| **1.20–1.40×** | Minimum maintenance covenant range |
| **1.00–1.20×** | Thin coverage; covenant waiver territory |
| **< 1.00×** | Debt service shortfall; default event |

### 4.4 Restricted Payments Basket Analysis

Restricted payments (dividends, share buybacks, junior debt payments) are governed by:

1. **Condition precedent:** No event of default (or incurrence default) outstanding
2. **Pro forma leverage test:** After giving effect to the payment, leverage ≤ specified ratio
3. **Builder basket:** Cumulative capacity = 50% of Consolidated Net Income since closing date + other addbacks (equity proceeds, asset sale proceeds, investment returns)
4. **Fixed baskets:** Small fixed-dollar baskets for management fees, ordinary course dividends

**Advisory:** Restricted payments covenant analysis requires review of the actual credit agreement and indenture definition of "Consolidated Net Income" and "Restricted Subsidiary." Definitions vary substantially.

### 4.5 Covenant Headroom Analysis

**Headroom = (Actual Metric − Covenant Threshold) / Covenant Threshold × 100%**

Advisors typically model EBITDA stress scenarios (10–25% downside) to assess covenant breach risk. Lenders may require waivers or amendments when headroom falls below ~10–15%.
