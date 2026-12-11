# Intercompany Elimination Requirements and Comparison

Load when: preparing intercompany eliminations or comparing jurisdictions.

## Part 5: Intercompany Elimination Requirements

### 5.1 Elimination Categories (ASC 810-10-45 / IFRS 10.B86)

At each consolidation close, eliminate **100%** of the following:

**Intercompany balances:**
- [ ] Intercompany receivables and payables (seller's receivable = buyer's payable at the same amount; mismatches signal cutoff errors or currency differences requiring investigation)
- [ ] Intercompany loans — principal balance in both entities
- [ ] Intercompany accrued interest on loans (interest income at lender = interest expense at borrower)
- [ ] Intercompany dividends declared but not yet received (dividend income at parent = dividends payable at subsidiary)

**Intercompany P&L transactions:**
- [ ] Intercompany sales (upstream and downstream) — seller's revenue = buyer's cost or capitalized amount
- [ ] Intercompany management fees, royalties, and service charges
- [ ] Intercompany rental income and expense

**Unrealized profit eliminations:**
- [ ] **Profit-in-inventory** (ASC 810-10-45-1 / IFRS 10.B86-B87): Eliminate intercompany profit embedded in inventory not yet sold to a third party. The full intercompany profit is eliminated regardless of NCI percentage (full elimination principle under both US GAAP and IFRS).
- [ ] **Profit on intercompany asset transfers** (e.g., PP&E sold between group entities): Eliminate the gain/profit and adjust the asset's carrying amount and depreciation schedule.
- [ ] **Profit on intercompany construction contracts** billed upstream.

### 5.2 Deferred Tax on Intercompany Eliminations

**ASC 740-10-25-3 / IAS 12.39**: When an intercompany profit is eliminated in consolidation, a temporary difference arises between the consolidated carrying amount and the tax base of the asset (which reflects the intercompany transfer price paid by the buying entity). This requires recognition of a deferred tax asset at the buyer's jurisdiction's enacted (US GAAP) or substantively enacted (IAS 12) tax rate.

**Example** (profit-in-inventory):
- Seller entity (Jurisdiction A, 25% tax rate) sells inventory to buyer entity (Jurisdiction B, 20% tax rate) at €1,000 cost + €200 profit.
- Buyer holds €200 unrealized profit in inventory at consolidation date.
- Consolidated elimination entry: Dr Retained Earnings (or COGS) €200; Cr Inventory €200.
- Deferred tax entry: Dr Deferred Tax Asset €40 (€200 × 20% — buyer's rate under IAS 12.39); Cr Income Tax Expense €40.
- Under US GAAP (ASC 740-10-25-3(e)): same deferred tax asset at buyer's enacted rate.

**Common error**: Using the seller's tax rate instead of the buyer's tax rate for the deferred tax on intercompany eliminations. IAS 12.39 explicitly states that deferred taxes arising from temporary differences in the consolidated financial statements are measured using the tax laws applicable to the entity that holds the asset.

### 5.3 Transfer Pricing and Elimination

**Arm's length pricing**: Intercompany transactions should be priced at arm's length for tax purposes (OECD Transfer Pricing Guidelines). When the transfer price differs from arm's length (e.g., cost-plus arrangements), the elimination in consolidation must still eliminate 100% of the intercompany profit. However:
- **Transfer pricing adjustments** by tax authorities post-period may require a retroactive adjustment to the intercompany transaction — creating a need to re-open eliminations.
- **Versioned elimination rules**: In a multi-year group structure, maintaining versioned transfer pricing policies per entity pair per period is recommended — enables traceability when tax authorities challenge a specific year's pricing.
- **Permanent establishment risk**: If an intercompany service arrangement creates a permanent establishment in a jurisdiction, additional local tax filings may be required — outside the consolidation scope but flagged as a risk dependency.

---


## Part 6: Multi-Jurisdiction IC Elimination Comparison

| Elimination Area | US GAAP (ASC 810) | IFRS (IFRS 10) | German HGB | JGAAP | CAS 33 | Ind AS 110 |
|---|---|---|---|---|---|---|
| Full vs. partial elimination of unrealized IC profit | **Full** elimination (100%) | **Full** elimination (IFRS 10.B86) | Full elimination (§ 304 HGB) | Full elimination (ASBJ Stmt 22) | Full elimination | Full (= IFRS 10) |
| Deferred tax on IC eliminations | Yes — ASC 740-10; buyer's enacted rate | Yes — IAS 12.39; buyer's substantively enacted rate | Yes — deferred taxes required (§ 306 HGB) | Yes — broadly aligned with IFRS | Yes — CAS 18 (deferred tax) | Yes — Ind AS 12 (= IAS 12) |
| NCI share of IC elimination | No adjustment to NCI for IC eliminations (full elimination regardless of NCI %) | Same — full elimination (NCI not relevant to elimination) | Full elimination | Full elimination | Full elimination | Full elimination |
| Upstream profit elimination (associate — equity method) | Investor's share only (ASC 323-10-35-7) | Investor's share only (IAS 28.28) | Investor's share only | Investor's share only | Investor's share only | Investor's share only |

---
