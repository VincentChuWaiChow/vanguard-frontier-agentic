# Liquidity Position Analysis

Load when: LCR, NSFR or corporate liquidity metrics are in scope.

## Part 2 — Liquidity Position Analysis (Basel III LCR/NSFR Framework)

### 2.1 Applicability

Basel III LCR and NSFR apply directly to **banks and SIFIs (systemically important financial institutions)**. Non-bank corporates are NOT directly subject. Corporate treasury teams use the framework for:
- Understanding banking counterparty behavior under stress
- Structuring revolving credit facility terms (banks price facilities per LCR treatment of committed lines)
- Benchmarking internal liquidity metrics

### 2.2 LCR — Liquidity Coverage Ratio (BCBS 238)

**Formula:** LCR = Stock of HQLA / Total net cash outflows over 30-day stress period ≥ 100%

**HQLA tiers:**
- Level 1: Coins and banknotes, central bank reserves, sovereign/central bank assets (0% haircut)
- Level 2A: Government/PSE securities (15% haircut; capped at 40% of total HQLA)
- Level 2B: RMBS, corporate bonds rated AA or higher, equity (25–50% haircut; capped at 15% of total HQLA)

**BIS Basel III Monitoring Exercise (Dec 31, 2024):**
- Group 1 banks (Tier 1 capital > €3B): weighted average LCR = **134.8%** (3 banks below 100% minimum)
- Group 2 banks: weighted average LCR = **181.2%**

**Official source:** [bis.org/publ/bcbs238.pdf](https://www.bis.org/publ/bcbs238.pdf)

### 2.3 NSFR — Net Stable Funding Ratio (BCBS 295 / BCBS 324)

**Formula:** NSFR = Available Stable Funding (ASF) / Required Stable Funding (RSF) ≥ 100%

**Time horizon:** 1-year funding profile (compared to LCR's 30-day stress)

**BIS Basel III Monitoring Exercise (Dec 31, 2024):**
- Group 1 banks: weighted average NSFR = **123.7%** (all banks above 100%)

**Official source:** [bis.org/bcbs/publ/d295.htm](https://www.bis.org/bcbs/publ/d295.htm) and [bis.org/bcbs/publ/d324.pdf](https://www.bis.org/bcbs/publ/d324.pdf)

### 2.4 Corporate Treasury Liquidity Metrics (Non-Bank)

| Metric | Formula | What it Measures |
|---|---|---|
| **Current ratio** | Current assets / Current liabilities | Short-term liquidity; >1× preferred |
| **Quick ratio** | (Cash + Receivables) / Current liabilities | Liquidity excluding inventory |
| **Cash conversion cycle** | DIO + DSO − DPO | Days to convert inventory to cash |
| **Revolving credit headroom** | Available facility − Outstanding draws | Liquidity buffer |
| **Days liquidity on hand** | Cash + Available revolving / Daily cash burn | Runway metric |
