# Part 2 — Rolling Forecasts

Load when: building or governing a rolling forecast.

## Part 2 — Rolling Forecasts

### 2.1 Rolling Forecast Defined

A rolling forecast extends the planning horizon forward by one period each time a period closes, maintaining a fixed look-ahead window (typically 12 or 18 months). Unlike a static annual budget, the rolling forecast is continuously refreshed and does not expire at fiscal year-end.

**Common configurations:**

| Configuration | Re-forecast Frequency | Look-ahead Horizon | Best For |
|---|---|---|---|
| **Monthly 12+0** | Monthly | 12 months rolling | High-volatility businesses; SaaS, retail |
| **Quarterly 4+8** | Quarterly | 12 months (4 quarters remaining) | Mid-market; moderate volatility |
| **Quarterly rolling 6Q** | Quarterly | 6 quarters always visible | Companies requiring 18-month liquidity visibility |
| **Monthly 18-month** | Monthly | 18 months rolling | Capital-intensive or project-based businesses |

### 2.2 Rolling Forecast vs. Static Annual Budget

| Characteristic | Static Annual Budget | Rolling Forecast |
|---|---|---|
| **Horizon** | Fixed 12 months (FY) | Always 12–18 months forward |
| **Update trigger** | Annual; re-forecast mid-year optional | Monthly or quarterly; continuous |
| **Decision relevance** | Decays as year progresses | Always decision-relevant |
| **Gaming risk** | High (sandbagging, hockey sticking) | Reduced by continuous accountability |
| **Management overhead** | Annual big-bang process | Ongoing; lighter per-cycle |
| **Use as performance target** | Common | Separate target vs. forecast distinction required |

**Critical governance point:** A rolling forecast should **describe what is expected**, not **what management wants**. Mixing target-setting into the forecast process reintroduces gaming. Best practice separates: (a) the rolling forecast (unbiased expectation), (b) annual targets (performance management), and (c) strategic plan (aspirational).

### 2.3 Forecast Accuracy Metrics

| Metric | Formula | What It Measures |
|---|---|---|
| **MAPE** | Mean(|Actual − Forecast| / Actual) × 100% | Average absolute percentage error; standard FP&A accuracy KPI |
| **Bias** | Mean(Forecast − Actual) / Mean(Actual) × 100% | Systematic over- or under-forecasting tendency |
| **RMSE** | √(Mean((Forecast − Actual)²)) | Penalizes large misses; useful for volatile line items |
| **Forecast vs. Budget variance** | (Forecast − Budget) / |Budget| × 100% | Current forecast deviation from the locked annual budget |

Gartner research (Finance Best Practices) suggests leading FP&A functions target MAPE < 5% for near-term (0–3 month) revenue forecasts and accept MAPE < 15% for 6–12 month horizons.

### 2.4 Rolling Forecast Process Governance

1. **Lock window:** Define which months/quarters are "locked" (no driver changes) vs. "open" (refresh window). Typical: current month + 1 locked; remaining horizon open.
2. **Driver ownership:** Each driver has a named business owner responsible for the refresh assumption. Finance consolidates; operations provides driver inputs.
3. **Materiality threshold:** Establish a materiality threshold for mandatory re-forecast triggers (e.g., >±5% variance in a key driver vs. last forecast triggers an out-of-cycle update).
4. **Calendar discipline:** Set a consistent re-forecast close date (e.g., day 5 of each month) to enforce deadline adherence across business units.
5. **Forecast vs. target separation:** Publish rolling forecast as a management information tool; maintain separate board-approved targets for incentive compensation.
