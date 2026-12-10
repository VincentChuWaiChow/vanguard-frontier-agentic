# Part 5 — Sensitivity and Scenario Analysis

Load when: running sensitivity, scenario, Monte Carlo or real-option analysis.

## Part 5 — Sensitivity and Scenario Analysis

### 5.1 Sensitivity Analysis (One-Way / Two-Way)

Test how NPV or IRR changes when one input varies (all others held constant).

**Typical one-way sensitivities for NPV:**

| Variable | Typical Range Tested |
|---|---|
| Discount rate (WACC) | ±100–200 bps |
| Terminal growth rate | ±50–100 bps |
| EBITDA margin | ±100–200 bps |
| Revenue growth rate | ±2–5 percentage points |
| Capital expenditure | ±10–20% of base case |
| Tax rate | ±5 percentage points |

**Tornado chart:** Rank inputs by magnitude of NPV impact (widest bar = highest sensitivity); identifies the key value driver.

**Two-way sensitivity table:** Matrix of NPV outcomes across two variables (e.g., WACC × terminal growth rate).

### 5.2 Scenario Analysis

Assign full sets of assumptions to discrete scenarios:

| Scenario | Description | Typical Purpose |
|---|---|---|
| Base case | Most likely operating outcome | Primary valuation anchor |
| Bull case | Optimistic growth, margins, synergies | Upside; defines acquisition premium ceiling |
| Bear case | Conservative growth; recession; integration failure | Downside; stress test; tests floor value |
| Downside / Stress | Severe recession or specific risk event | Impairment testing; lender / rating agency use |

**Probability-weighted NPV:** E[NPV] = p_bull × NPV_bull + p_base × NPV_base + p_bear × NPV_bear

### 5.3 Monte Carlo Simulation

Assign probability distributions to key inputs → simulate thousands of outcomes → derive NPV distribution, mean, standard deviation, and probability of negative NPV.

**Useful when:** Many correlated inputs; need to quantify full distribution of outcomes rather than just a few scenarios.

**Caution:** Output quality depends entirely on input distributions assumed; garbage-in-garbage-out risk is high. Document and disclose all distributional assumptions.

### 5.4 Real Options

Some investments embed optionality — the right but not the obligation to expand, abandon, defer, or switch operations. Standard DCF undervalues investments with significant embedded optionality.

| Option Type | Example | Valuation Method |
|---|---|---|
| Option to expand | Phase 2 capacity addition if Phase 1 succeeds | Black-Scholes or binomial tree |
| Option to abandon | Sell asset if market deteriorates | Put option analogy |
| Option to defer | Delay project start to resolve uncertainty | Call option on project |
| Option to switch | Switch production between products | Portfolio of options |

**Advisory note:** Real option valuation requires explicit modeling of uncertainty (volatility of project value) and is inherently subjective. Use as a qualitative sanity check for highly uncertain projects rather than as a hard valuation output.
