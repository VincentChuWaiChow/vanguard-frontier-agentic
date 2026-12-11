# Part 1 — Driver-Based Budgeting

Load when: designing a driver-based budget.

## Part 1 — Driver-Based Budgeting

### 1.1 What Is Driver-Based Budgeting?

Driver-based budgeting links financial line items to measurable operational or business drivers rather than building budgets from prior-year actuals with percentage increments. The core premise: if you control the drivers, you control the financial outcomes.

**Key distinctions from traditional budgeting:**

| Dimension | Traditional (Incremental) | Driver-Based |
|---|---|---|
| **Starting point** | Prior-year actuals | Operational drivers (units, headcount, capacity) |
| **Update cadence** | Annual; rarely refreshed | Refreshable as drivers change |
| **Accountability** | Finance owns line items | Operations owns driver assumptions |
| **Variance analysis** | Unexplained variance buckets | Traceable to driver-level root causes |
| **Scenario capability** | Limited; manual respinning | Embedded; drivers change → financials recompute |

### 1.2 Driver Hierarchy

A well-structured driver-based model follows a hierarchy:

1. **External / macro drivers** — GDP growth, industry demand, commodity prices, FX rates (not controllable; modeled as assumptions).
2. **Commercial drivers** — Volume (units sold, customers, ARR bookings), price (average selling price, discount rate), mix (product/channel/geography).
3. **Operational drivers** — Headcount (by role, grade), utilization (capacity %), productivity (units per FTE), capital intensity (CapEx per unit of capacity).
4. **Financial outputs** — Revenue (volume × price × mix), COGS (units × standard cost), OpEx (headcount × loaded cost per FTE), CapEx, working capital (DSO, DIO, DPO).

### 1.3 Revenue Driver Design by Business Model

| Business Model | Primary Revenue Driver | Supporting Drivers |
|---|---|---|
| **SaaS / subscription** | ARR (new bookings + expansion − churn) | Logo count, ARPU, NRR, churn rate |
| **Manufacturing** | Units × ASP | Capacity utilization, yield, scrap rate, channel mix |
| **Professional services** | Billable hours × bill rate | Utilization rate (%), headcount by grade, realization rate |
| **Retail** | Transactions × basket size | Foot traffic, conversion rate, same-store sales growth |
| **Financial services** | AUM × fee rate | AUM growth (net inflows + market performance), fee compression |
| **Healthcare** | Patient visits × reimbursement rate | Payer mix, case mix, denial rate |

### 1.4 Model Design Principles

- **No circular references** without iterative calculation enabled; flag circularity risks (e.g., revenue-dependent bonuses feeding into SG&A).
- **Single source of truth for each driver** — one input cell, referenced everywhere; no hardcoded repetition.
- **Sensitivity flagging** — identify the top 5 drivers by model sensitivity (partial derivative of net income to each driver). These are the "model risk" levers.
- **Auditability** — each financial output cell must be traceable to driver inputs through a documented formula chain.
- **Version control** — freeze budget versions at board approval; maintain separate actuals-vs-budget overlay.

### 1.5 US GAAP / IFRS / UK FRS 102 Considerations in Budget Design

- **Revenue recognition timing (ASC 606 / IFRS 15):** Bookings or orders ≠ recognized revenue. Budget must incorporate recognition timing: percentage-of-completion, point-in-time delivery, variable consideration constraint (ASC 606-10-32-11 / IFRS 15.56). SaaS deferred revenue waterfall requires explicit modeling.
- **Lease treatment (ASC 842 / IFRS 16 / FRS 102 Section 20):** Operating leases create ROU assets and lease liabilities on balance sheet under ASC 842 and IFRS 16; EBITDA impact differs (IFRS 16 removes rent from EBITDA, adding depreciation + interest). Budget and forecast models must reflect the correct standard.
- **Revenue capitalization vs. expensing (ASC 350-40 / IAS 38):** Internal-use software costs: capitalize vs. expense decision affects R&D OpEx budget under both standards, with different criteria.
