# 13-Week Rolling Cash Flow Forecasting

Load when: a 13-week forecast, IAS 7 presentation or forecasting failure modes are in scope.

## Part 5 — 13-Week Rolling Cash Flow Forecasting

### 5.1 Direct Method Structure

The 13-week rolling cash flow forecast uses the **direct method** — actual receipts and disbursements:

```
Operating Receipts
  + Customer collections (based on AR aging + payment terms)
  + Other operating receipts (government grants, insurance proceeds)
= Total Operating Receipts

Operating Disbursements
  - Payroll and benefits
  - Supplier payments (based on AP aging + DPO)
  - Rent and occupancy
  - Utilities
  - Tax payments (estimated quarterly payments, VAT/GST settlements)
  - Debt service (interest and scheduled principal)
  - Capital expenditures (discretionary vs. committed)
= Total Operating Disbursements

Net Operating Cash Flow (before financing)

Financing Activities
  + Revolving credit facility draws
  - Revolving credit facility repayments
  + Other financing inflows
= Net Cash Change

Opening Cash Balance
+ Net Cash Change
= Closing Cash Balance
```

### 5.2 IAS 7 — Cash Flow Statement Presentation

| Item | IAS 7 Classification Options | ASC 230 (US GAAP) |
|---|---|---|
| **Interest paid** | Operating **or** Financing (IAS 7.31–33) | **Operating only** (ASC 230-10-45-17) |
| **Interest received** | Operating **or** Investing (IAS 7.31–33) | **Operating only** (ASC 230-10-45-16) |
| **Dividends paid** | Operating **or** Financing (IAS 7.34) | **Financing only** (ASC 230-10-45-15) |
| **Dividends received** | Operating **or** Investing (IAS 7.34) | **Operating only** (ASC 230-10-45-16) |
| **Direct method** | **Encouraged** (IAS 7.19) | Permitted (ASC 230-10-45-25) |
| **Indirect method** | Permitted (IAS 7.18) | **Most common** in practice |

**IAS 7.44–44D — Supplier Finance Arrangement Disclosures (2024 amendments):** Entities must provide a reconciliation showing movements in supplier finance arrangement balances, to help users understand the impact on liquidity and cash flows.

### 5.3 Common Forecasting Failure Modes

| Failure Mode | Description | Remedy |
|---|---|---|
| **AR timing mismatch** | Assuming payment on terms rather than actual payment behavior | Use actual payment lag from AR aging analysis |
| **Seasonal demand ignored** | Uniform daily run rate applied to seasonal businesses | Model seasonal peaks and troughs explicitly |
| **Tax payment timing** | Missing estimated tax, VAT/GST, payroll tax due dates | Calendar-driven tax schedule overlay |
| **RCF draw/repayment** | Revolving credit facility mechanics not modeled | Include borrowing base availability and covenant headroom |
| **One-time items excluded** | CapEx, restructuring, M&A payments not included | Separate line item for committed non-recurring items |
| **Over-optimistic collections** | DSO improvement assumed too quickly | Conservative collection lag; sensitivity scenario |
