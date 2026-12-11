# Part 1 — Investment Appraisal Methods

Load when: appraising a project (NPV, IRR, MIRR, payback, PI).

## Part 1 — Investment Appraisal Methods

### 1.1 Net Present Value (NPV)

**Formula:**

NPV = Σ [CF_t / (1 + r)^t] − C₀

where CF_t = after-tax cash flow in period t, r = discount rate (hurdle rate or WACC), C₀ = initial capital outlay, t = 1 … n.

**Decision rule:** Accept if NPV > 0; reject if NPV < 0. Between mutually exclusive projects, choose the highest positive NPV.

**Key inputs:**
- Free cash flow to firm (FCFF) or free cash flow to equity (FCFE) depending on whether WACC or cost of equity is the discount rate
- Terminal value (Gordon Growth Model or Exit Multiple): TV_n = [FCF_n × (1 + g)] / (WACC − g) or TV_n = EBITDA_n × EV/EBITDA_exit
- Tax shield treatment: WACC method (after-tax cost of debt) vs. APV method (explicit PV of tax shields)

**Common errors:**
- Using nominal cash flows with a real discount rate (or vice versa)
- Double-counting the tax shield in both cash flows and the discount rate
- Ignoring changes in net working capital (NWC) as a cash flow component
- Omitting terminal value entirely or using an unrealistic growth rate g ≥ WACC

### 1.2 Internal Rate of Return (IRR)

**Definition:** The discount rate r* that sets NPV = 0.

NPV = Σ [CF_t / (1 + r*)^t] − C₀ = 0 → solve for r*

**Decision rule:** Accept if IRR > hurdle rate (WACC or required return); reject if IRR < hurdle rate.

**IRR pitfalls:**

| Pitfall | Description | Remedy |
|---|---|---|
| Multiple IRRs | Occurs with non-conventional cash flow sign changes | Use MIRR or NPV profile |
| Scale insensitivity | IRR ignores project size; a small project can have a higher IRR than a larger NPV project | Always compare on NPV or incremental IRR |
| Reinvestment rate assumption | IRR implicitly assumes reinvestment at the IRR rate, which may be unrealistic | Use MIRR with explicit reinvestment rate |
| Mutually exclusive projects | Higher IRR project may have lower NPV if cash flow timing differs | Choose by NPV for mutually exclusive decisions |

### 1.3 Modified Internal Rate of Return (MIRR)

**Formula:**

MIRR = [FV(positive cash flows, reinvestment rate) / PV(negative cash flows, financing rate)]^(1/n) − 1

**Decision rule:** Accept if MIRR > cost of capital.

**Advantage over IRR:** Eliminates multiple IRR problem and uses explicit reinvestment rate (typically WACC) rather than the implicit reinvestment assumption in IRR.

### 1.4 Payback Period

**Formula:**

Payback = Year before full recovery + (Remaining cost / Cash flow in recovery year)

**Decision rule:** Accept if payback ≤ maximum acceptable payback period (management-defined).

**Limitations:**
- Ignores time value of money
- Ignores cash flows after payback period
- Useful as a liquidity screen; should not be the primary capital budgeting criterion

### 1.5 Discounted Payback Period

**Formula:** Same as payback, but uses PV of each cash flow (discounted at the hurdle rate).

**Advantage:** Accounts for time value of money. Still ignores cash flows after payback period.

### 1.6 Profitability Index (PI)

**Formula:**

PI = PV of future cash flows / Initial investment = (NPV + C₀) / C₀ = 1 + NPV/C₀

**Decision rule:** Accept if PI > 1 (equivalent to NPV > 0). Useful for capital rationing — rank projects by PI when budget is constrained.

### 1.7 Decision Matrix

| Metric | Primary Use Case | Handles Mutually Exclusive? | Handles Capital Rationing? |
|---|---|---|---|
| NPV | Primary criterion — maximizes firm value | Yes (pick highest positive NPV) | No (use PI for rationing) |
| IRR | Intuitive hurdle rate comparison | No (can conflict with NPV) | No |
| MIRR | Corrects IRR reinvestment assumption | Better than IRR; still may conflict | No |
| Payback | Liquidity screen; secondary check | No | No |
| Discounted Payback | Time-value-adjusted liquidity screen | No | No |
| PI | Capital rationing when budget is binding | No | Yes |
