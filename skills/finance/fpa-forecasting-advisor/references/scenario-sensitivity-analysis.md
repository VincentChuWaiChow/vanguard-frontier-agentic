# Part 3 — Scenario and Sensitivity Analysis

Load when: running scenario, sensitivity or Monte Carlo analysis.

## Part 3 — Scenario and Sensitivity Analysis

### 3.1 Scenario Analysis Framework

Scenario analysis tests the financial model under distinct, internally-consistent sets of assumptions representing plausible futures. Distinguish from sensitivity analysis (one-variable-at-a-time).

**Standard three-scenario structure:**

| Scenario | Characterization | Driver Posture |
|---|---|---|
| **Base case** | Most likely outcome; management's central expectation | Central driver assumptions |
| **Upside case** | Favorable deviation; realistic optimistic outcome | Top-quartile driver performance |
| **Downside case** | Adverse deviation; stress scenario; not worst-case | Adverse but plausible driver deterioration |
| **Severe downside (optional)** | Stress test / going-concern assessment | Extreme but theoretically possible shock |

**Scenario governance:** Each scenario must have a narrative ("what has to be true for this scenario to materialize") and be internally consistent (e.g., upside revenue without corresponding upside in COGS or headcount is not internally consistent).

### 3.2 Sensitivity Analysis

Sensitivity analysis varies one driver at a time while holding all others constant, measuring the impact on a target output (e.g., EBIT, EPS, free cash flow).

**Tornado chart construction:**
1. Define target output metric (e.g., annual EBIT).
2. Identify top 8–12 drivers by model sensitivity.
3. For each driver, compute output at +10% and −10% variation from base.
4. Sort by absolute range of output change (widest bar = most sensitive driver).
5. The tornado chart visualizes which drivers dominate model uncertainty.

**Two-variable sensitivity table (data table):**
Present output as a matrix (rows = driver 1 variation, columns = driver 2 variation). Common pairs: revenue growth rate × gross margin; headcount growth × attrition rate; ASP × volume.

### 3.3 Monte Carlo Simulation Applicability

Monte Carlo applies when:
- Multiple drivers are uncertain and potentially correlated.
- Management needs a probability distribution of outcomes (P10/P50/P90), not just point estimates.
- Risk quantification is required for board, lenders, or auditors (e.g., for going-concern assessment, covenant compliance, or impairment testing).

**Practical implementation:** Define probability distributions for top 5–10 uncertain drivers (triangular or PERT distributions for bounded variables; log-normal for positively skewed drivers). Run 1,000–10,000 simulations. Report P10 / P50 / P90 output distribution.

**Limitation:** Monte Carlo requires driver correlation assumptions. Ignoring correlation (e.g., revenue and gross margin often decline together in a recession) understates downside tail risk.

### 3.4 Revenue Scenario Modeling and ASC 606 / IFRS 15 Interaction

Variable consideration (volume rebates, performance bonuses, clawbacks) must be constrained in revenue recognition: include only to the extent it is "highly probable" (IFRS 15.56) or "probable" (ASC 606-10-32-11) that a significant revenue reversal will not occur. In scenario models:
- Upside revenue from volume bonuses may not be recognizable until threshold is met.
- Downside scenarios triggering clawbacks require reversal of previously recognized variable consideration.
- Forecast-to-actual variance analysis must separate recognized revenue from bookings and billings.
