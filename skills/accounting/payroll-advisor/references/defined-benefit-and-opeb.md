# Defined Benefit Plans and OPEB

Load when: the question involves pension accounting, OCI mechanics or OPEB.

## Part 3: Defined Benefit Plans

### Funded Status Recognition

| Framework | Balance Sheet Treatment | Standard |
|---|---|---|
| US GAAP (ASC 715-30) | Recognize the **funded status** immediately: funded status = fair value of plan assets − projected benefit obligation (PBO). Overfunded plan → non-current asset; underfunded plan → current + non-current liability | ASC 715-20-25-1 |
| IFRS (IAS 19) | Recognize **net defined benefit liability (asset)** = present value of defined benefit obligation (DBO) − fair value of plan assets | IAS 19.63 |

**PBO vs. DBO**: Both represent the actuarial present value of benefits attributed to employee service to date, using projected future salary levels. Functionally equivalent measures under the two frameworks; terminology differs.

### Net Periodic Pension Cost / Net Interest and Service Cost

#### US GAAP Components (ASC 715-30-35-1)

| Component | Description |
|---|---|
| Service cost | PV of benefits earned by employees during the current period |
| Interest cost | Increase in PBO due to passage of time (PBO × discount rate) |
| Expected return on plan assets | Credit: reduces net periodic cost (expected, not actual) |
| Amortization of prior service cost | Recognized in OCI; amortized over remaining service period of active employees (or over life expectancy if plan is frozen) |
| Amortization of actuarial gains/losses | Recognized in OCI; amortized using corridor method (optional) or faster recognition |
| Amortization of transition obligation/asset | Remaining balance amortized over expected service period |

Note: Post-2006, the "minimum liability" concept was eliminated. Under ASC 715, all overfunded/underfunded status is on the balance sheet, with the offset in AOCI.

#### IFRS Components (IAS 19.120)

| Component | P&L or OCI |
|---|---|
| Service cost (current + past service cost + gains/losses on settlement) | P&L |
| Net interest on the net defined benefit liability (asset) | P&L |
| Re-measurements (actuarial gains/losses; return on assets ex interest; asset ceiling effect) | **OCI — NEVER recycled to P&L** |

**CRITICAL GAAP vs. IFRS divergence — re-measurement recycling**:
- **IFRS (IAS 19.93)**: Re-measurements recognized in OCI are **never subsequently recycled (reclassified) to profit or loss**. They accumulate permanently in equity.
- **US GAAP (ASC 715-30-35-25)**: Actuarial gains and losses recognized in AOCI **may be amortized to P&L** using the corridor approach (amortize excess above 10% of the greater of PBO or plan assets) or a faster method. This recycling does occur; IFRS prohibits it.

### Actuarial Assumptions

| Assumption | US GAAP | IFRS |
|---|---|---|
| Discount rate | High-quality fixed income investments with currency and duration matching the benefit obligation (ASC 715-30-35-43) | High-quality corporate bonds denominated in the currency of benefits; if no deep market, use government bond yield (IAS 19.83) |
| Salary growth rate | Best estimate of future compensation levels including seniority, merit, and inflation | Same principle (IAS 19.87) |
| Mortality tables | Society of Actuaries (SOA) mortality tables, regularly updated (e.g., MP-2021 improvement scale) | Jurisdiction-appropriate actuarial tables |
| Expected return on plan assets (US GAAP only) | Long-term expected rate of return on plan assets; separate from discount rate; smoothing of plan asset gains/losses | Not used; IFRS uses actual return less interest component in re-measurements |

### OCI Mechanics Summary

| Item | ASC 715 (AOCI) | IAS 19 (OCI) |
|---|---|---|
| Actuarial gains/losses | Recognized in AOCI; may be recycled to P&L via amortization | Recognized in OCI; **never recycled** |
| Prior service cost | Recognized in AOCI; amortized to P&L over remaining service | Recognized in P&L immediately as past service cost (IAS 19.103) |
| Net gain/loss on settlement | Recognized in P&L | Recognized in P&L |

---

## Part 4: Post-Retirement Benefits Other Than Pensions (OPEB) — ASC 715-60

OPEB is a US GAAP concept (primarily retiree medical benefits). Under IFRS, all long-term employee benefits including post-retirement medical are governed by IAS 19.

### Key OPEB Concepts (ASC 715-60)

| Concept | Description |
|---|---|
| Accumulated postretirement benefit obligation (APBO) | PV of expected future benefits attributed to employee service to date (analogous to PBO for pensions, but for OPEB) |
| Health care cost trend rate | The assumed rate of increase in per-capita health care costs; highly sensitive assumption (a 1% change can materially affect APBO) |
| Substantive plan concept | The benefit obligation should be based on the substantive plan (actual past and current practice) rather than the written plan document if they differ |
| Attribution period | Benefits attributed to service from hire date through full eligibility date (not necessarily through expected retirement date) |

Source: ASC 715-60-25; ASC 715-60-35

---
