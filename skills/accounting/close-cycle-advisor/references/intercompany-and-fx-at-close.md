# Intercompany Elimination and FX Translation at Close

Load when: eliminating intercompany balances or checking FX translation errors at close.

## Part 4: Intercompany Elimination Requirements

### Consolidation Standards

| Area | US GAAP (ASC 810) | IFRS 10 |
|---|---|---|
| Consolidation basis | Control model (majority voting interest, or VIE model for special purpose entities) | Control model (power over investee, exposure to variable returns, ability to use power to affect returns) |
| VIE / Structured entities | Detailed VIE guidance (ASC 810-10-15) — primary beneficiary consolidates | IFRS 10 structured entity guidance (less prescriptive; no VIE concept) |

### Intercompany Elimination Checklist

At each close, eliminate:
- [ ] Intercompany receivables and payables (both entities must record the same balance; mismatches = cutoff errors)
- [ ] Intercompany revenue and expense (trading entity's revenue = purchasing entity's cost or capitalized asset)
- [ ] Unrealized profit on intercompany inventory transfers (profit must be deferred until inventory sold to third party)
- [ ] Intercompany dividends declared but not yet received
- [ ] Intercompany loans (principal and accrued interest in both directions)
- [ ] Goodwill on intercompany acquisition of minority stake
- [ ] Deferred tax on unrealized intercompany profit elimination

**Most common intercompany close error**: Time-zone cutoff mismatches — the seller recognizes revenue in one period (Month-end in European time zone), and the buyer records the purchase in the next period (Month-end in US time zone the same calendar day). Elimination will fail until both sides are in the same period.

---


## Part 5: FX Translation Errors at Close (ASC 830 / IAS 21)

### The Two-Methodology Requirement

**Remeasurement** (temporal method) — used when an entity's records are kept in a currency other than its functional currency:
- Monetary items (cash, receivables, payables): current rate at balance sheet date → P&L impact
- Non-monetary items (inventory, PP&E, equity): historical rate → no P&L impact
- Source: ASC 830-10-45-17 / IAS 21.23

**Translation** (current rate method) — used to translate a subsidiary's functional currency financial statements into the parent's presentation currency:
- All assets and liabilities: closing rate at balance sheet date
- Income statement: average rate for the period
- Equity: historical rate (except dividends: rate at declaration date)
- Difference: OCI (Cumulative Translation Adjustment — CTA under ASC 830; Translation Reserve under IAS 21)
- Source: ASC 830-30-45-3 / IAS 21.39–21.42

**Common close error**: Using average rate for balance sheet items (which should use closing rate), or using closing rate for income statement items (which should use average rate).

---
