# Inventory Management

Load when: EOQ, safety stock, ABC analysis, inventory valuation or DIO is in scope.

## Part 4 — Inventory Management

### 4.1 EOQ — Economic Order Quantity

**Formula:** EOQ = √(2DS / H)

Where:
- D = Annual demand (units)
- S = Ordering cost per order ($)
- H = Holding cost per unit per year ($)

**Assumptions:** Constant demand; instantaneous replenishment; no quantity discounts; no shortages. Relax assumptions for real-world modifications (EOQ with quantity discounts; production run model; probabilistic demand).

### 4.2 Safety Stock

**Formula (simple):** Safety Stock = Z × σ_LT × √LT

Where:
- Z = Service level factor (e.g., 1.65 for 95%; 2.05 for 98%; 2.33 for 99%)
- σ_LT = Standard deviation of daily demand
- LT = Lead time in days

**Reorder Point:** ROP = (Average daily demand × Lead time) + Safety Stock

### 4.3 ABC Analysis

| Category | % of SKUs | % of Inventory Value | Control Level |
|---|---|---|---|
| **A** | ~10–20% | ~70–80% | Tight: frequent review, low safety stock tolerance, senior oversight |
| **B** | ~20–30% | ~15–20% | Moderate: periodic review |
| **C** | ~50–70% | ~5–10% | Light: bulk order; high safety stock relative to value |

### 4.4 Inventory Valuation — IFRS (IAS 2) vs. US GAAP (ASC 330)

| Feature | **IAS 2 (IFRS)** | **ASC 330 (US GAAP)** |
|---|---|---|
| **Permitted cost formulas** | FIFO or weighted average only | FIFO, weighted average, **LIFO** permitted |
| **LIFO** | **Prohibited** (IAS 2.25) | Permitted; LIFO reserve required in notes |
| **Write-down basis** | Lower of cost and **net realizable value** (NRV) (IAS 2.9) | Lower of cost and **net realizable value** (ASC 330-10-35-1B; FASB ASU 2015-11 aligned with IFRS) |
| **Write-down reversal** | **Permitted** if circumstances that caused write-down no longer exist (IAS 2.33) | **Not permitted** (ASC 330-10-35-14) |
| **Abnormal idle facility cost, freight, handling** | Excluded from inventory cost; expensed as incurred (IAS 2.16–2.18) | Excluded from inventory cost (ASC 330-10-30-7) |
| **Borrowing costs** | Excluded unless qualifying asset (IAS 23); most inventory is not a qualifying asset | Generally excluded (ASC 835-20) |

**LIFO → IFRS conversion impact:** US companies reporting under IFRS must eliminate LIFO inventory layers. In periods of rising prices, LIFO carries lower inventory balances than FIFO/weighted average → IFRS conversion typically increases inventory and retained earnings (LIFO reserve unwinding). This is a significant consideration for cross-border M&A and IFRS adoption projects.

### 4.5 Inventory Turnover and DIO

**Inventory Turnover = COGS / Average Inventory**

**DIO = 365 / Inventory Turnover** (or: (Average Inventory / COGS) × 365)

High inventory turnover / low DIO → lean operations; but excessive reduction creates stockout risk. Balance against service level targets.
