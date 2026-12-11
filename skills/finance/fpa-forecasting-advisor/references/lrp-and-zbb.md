# Part 5 — Long-Range Planning (LRP) and Zero-Based Budgeting (ZBB)

Load when: doing long-range planning, zero-based budgeting or integrated three-statement modelling.

## Part 5 — Long-Range Planning (LRP) and Zero-Based Budgeting (ZBB)

### 5.1 Long-Range Planning Framework

A long-range plan (LRP) typically covers a 3–5 year horizon and serves as the bridge between the annual budget and the company's strategic plan. Key components:

**LRP construction sequence:**
1. **Strategic assumption setting** — top-down: market size (TAM/SAM), market share trajectory, pricing assumptions, macroeconomic inputs (GDP, inflation, FX).
2. **Revenue build** — bottoms-up from commercial drivers (accounts, products, geographies) reconciled to top-down strategic assumptions.
3. **Margin structure** — gross margin evolution (scale benefits, mix shift, input cost trajectory), operating leverage assumptions.
4. **Integrated financial model** — P&L → working capital → CapEx → cash flow statement → balance sheet. Model must balance (∆Assets = ∆Liabilities + ∆Equity).
5. **WACC and terminal value (for valuation-linked LRPs)** — CAPM-based equity cost (Damodaran equity risk premium methodology; Rf = current 10-year Treasury yield; β from comparable companies), plus cost of debt, target capital structure. Terminal value: Gordon Growth Model or EV/EBITDA exit multiple.
6. **Sensitivity / scenario overlay** — LRP base, strategic upside, strategic downside.
7. **LRP vs. budget reconciliation** — Year 1 of LRP should reconcile to the annual budget with documented variances.

**LRP refresh cadence:** Typically annual (aligned with strategic planning cycle), with a mid-year "pulse check" for material assumption changes.

### 5.2 Zero-Based Budgeting (ZBB)

Zero-based budgeting requires each budget cycle to justify all expenditures from zero, rather than starting from prior-year actuals. Originally developed at Texas Instruments and popularized by Peter Pyhrr (1970s); widely re-adopted in private equity-backed portfolio companies and cost-optimization programs.

**ZBB methodology:**

1. **Decision package construction** — every cost center manager prepares packages describing activities, their costs, and their purpose, ranked by priority.
2. **Cost classification** — classify all costs as: (a) essential / regulatory / contractual (must fund), (b) value-adding (fund if justified), (c) discretionary / nice-to-have (fund only after (a) and (b) satisfied).
3. **Ranking and resource allocation** — management allocates funding across decision packages in priority order until budget envelope is exhausted.
4. **Sunset rule** — every cost must be re-justified each cycle; no automatic carry-forward.

**ZBB variants:**

| Variant | Description | Best For |
|---|---|---|
| **Full ZBB** | All costs re-justified from zero annually | Turnaround / cost-crisis situations |
| **Modified ZBB** | ZBB applied to discretionary spend only; fixed costs carry forward | Ongoing cost discipline without full re-justification overhead |
| **Zero-based mindset** | Cultural orientation toward justifying every dollar; not a formal process | Embedded in rolling forecast governance |
| **Rotational ZBB** | Different cost categories subjected to full ZBB on a rotating multi-year cycle | Sustainable long-term cost management |

**ZBB vs. traditional budgeting:**

| Dimension | Traditional (Incremental) | Zero-Based |
|---|---|---|
| **Starting point** | Prior-year actuals + ∆% | Zero |
| **Time investment** | Lower (annual) | Higher (especially in first cycle) |
| **Cost discovery** | Limited; stranded costs persist | High; surface hidden and stranded costs |
| **Culture impact** | Reinforces existing spend patterns | Challenges assumptions; builds cost awareness |
| **Risk** | Perpetuates inefficiencies | Operational disruption if poorly governed |

### 5.3 Integrated P&L / Balance Sheet / Cash Flow Modeling

A fully integrated financial model ensures the three statements are mechanically linked:

- **P&L → Retained earnings** on balance sheet (Net income → Equity section).
- **P&L → Cash flow statement** (Net income is the starting point for indirect method operating cash flows; ASC 230 / IAS 7).
- **Working capital changes** (∆AR, ∆Inventory, ∆AP, ∆Deferred Revenue) flow from P&L assumptions to both the balance sheet and operating cash flows.
- **CapEx** flows from the CapEx schedule to: (a) PP&E on the balance sheet, (b) investing activities on the cash flow statement.
- **Depreciation** flows from the fixed asset schedule to: (a) COGS or SG&A on the P&L, (b) non-cash add-back in operating cash flows (indirect method).
- **Debt / financing** — new borrowings / repayments flow through the balance sheet and financing activities; interest flows to P&L (and P&L → cash via interest paid in operating or financing activities per entity's accounting policy).
- **Balance sheet check** — Total assets = Total liabilities + Total equity must hold every period. A persistent balance sheet imbalance indicates a modeling error.

**Model validation checklist:**
- [ ] Balance sheet balances every period
- [ ] Cash per balance sheet ties to ending cash on cash flow statement
- [ ] Retained earnings roll (Opening RE + Net income − Dividends = Closing RE) ties to equity section
- [ ] Deferred revenue schedule reconciles to balance sheet deferred revenue line
- [ ] Working capital drivers (DSO, DIO, DPO) are explicitly modeled and consistent with P&L assumptions
