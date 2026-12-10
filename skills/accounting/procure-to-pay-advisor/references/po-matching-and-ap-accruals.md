# PO Matching and AP Accruals

Load when: the question involves 2/3/4-way matching, variances, GRNI or AP cutoff.

## Part 1: PO Matching — 2-Way, 3-Way, and 4-Way

### Matching Types

| Match Type | Documents Compared | What Is Verified |
|---|---|---|
| **2-way match** | PO vs. supplier invoice | Price, quantity, terms |
| **3-way match** | PO vs. goods receipt (GRN) vs. supplier invoice | Price, quantity, and physical receipt confirmed |
| **4-way match** | PO vs. GRN vs. inspection record vs. supplier invoice | Price, quantity, receipt, and quality/inspection sign-off |

**Best practice**: 3-way matching is the minimum standard for goods purchases. 4-way matching is appropriate for regulated industries (pharmaceuticals, aerospace, food safety) or high-value capital equipment where inspection sign-off is contractually required.

### Purchase Price Variance (PPV)

PPV arises when the actual invoiced price differs from the standard or PO price:

```
PPV = (Actual Price − Standard/PO Price) × Quantity Received
```

- **Favorable PPV**: actual price < PO price → credit to PPV account.
- **Unfavorable PPV**: actual price > PO price → debit to PPV account.

**Accounting treatment by jurisdiction:**

| Jurisdiction | Standard | PPV Treatment |
|---|---|---|
| US GAAP | ASC 330-10 (Inventory) | Capitalize into inventory cost or expense if immaterial; significant variances may require allocation to COGS and ending inventory |
| IFRS | IAS 2.10 | Included in cost of inventory; abnormal purchase cost variances expensed immediately (IAS 2.16) |
| German HGB | §255 HGB (Herstellungskosten) | Cost of purchase (Anschaffungskosten) — invoiced price + ancillary costs; price variances absorbed into inventory at actual cost |
| JGAAP | ASBJ Statement No. 9 | Actual cost or standard cost (with variance adjustment to COGS) |

### Quantity Variance

Quantity variance arises when goods received quantity differs from invoiced quantity:

- **Short delivery**: invoice quantity > GRN quantity → dispute or accrue liability only for quantity received.
- **Over-delivery**: invoice quantity < GRN quantity → accrue full received quantity; issue debit note or request corrected invoice.

**Control**: Quantity variances should be cleared within the period or escalated to the buyer for vendor dispute resolution. Unresolved quantity variances older than 90 days are a common audit finding.

### Tolerance Policies

Typical industry tolerance bands for PO matching:

| Type | Common Tolerance |
|---|---|
| Price tolerance | ±1–3% of PO unit price |
| Quantity tolerance | ±2–5% of PO quantity |
| Amount tolerance | ±$500 or ±2% of invoice total (whichever is lower) |

Tolerances exceeding these bands typically require buyer/controller approval before payment release.

---

## Part 2: AP Accruals — GRNI and Period-End Cutoff

### Goods Received Not Invoiced (GRNI) Accrual

At period end, goods may be received but the supplier invoice not yet processed. GAAP requires accrual of the liability:

**Journal at period end (accrual):**
```
DR  Inventory / Expense (at PO price or estimated cost)
  CR  GRNI Accrual (Accrued Liabilities)
```

**Journal in subsequent period (reversal):**
```
DR  GRNI Accrual
  CR  Inventory / Expense
```
Then the actual invoice is processed normally through AP.

### GRNI Accrual — Multi-Jurisdiction Standard Basis

| Jurisdiction | Standard | Accrual Basis |
|---|---|---|
| US GAAP | ASC 420, ASC 450-20-25 | Probable and reasonably estimable obligation; accrue when obligation incurred (receipt of goods transfers risk/reward) |
| IFRS | IAS 37.14 | Present obligation as result of past event (receipt); probable outflow; reliably estimable → recognize provision/accrual |
| German HGB | §249 Abs. 1 HGB | Rückstellungen (provisions) must be recognized for uncertain liabilities — HGB is more prudent: recognize even when probability < 50% in some interpretations; Imparitätsprinzip (imparity principle) requires recognition of risks even before they are fully crystallized |
| JGAAP | ASBJ Conceptual Framework | Accrual basis broadly consistent with IFRS; no formal IAS 37 equivalent but practice aligns |
| India Ind AS | Ind AS 37 (= IAS 37) | Same as IFRS (IAS 37.14) |
| China CAS | CAS No. 13 (Contingencies) | Broadly consistent with IAS 37 |

**Key HGB divergence**: Under §249 HGB, provisions for uncertain liabilities (ungewisse Verbindlichkeiten) must be recognized as soon as the obligation is probable — the HGB Imparitätsprinzip means losses and obligations are recognized earlier than under IFRS/US GAAP in some cases. GRNI at HGB balance sheet date must be provisioned regardless of materiality threshold.

### AP Cutoff Procedures

Period-end AP cutoff checklist:

- [ ] All GRNs dated on or before the last day of the period are matched against invoices or accrued as GRNI.
- [ ] All invoices dated on or before the period end are posted to AP, even if payment terms extend beyond the period.
- [ ] Purchase orders with partial deliveries: accrue only for the received portion.
- [ ] Service accruals: accrue for services performed to period end per contract milestones even without an invoice.
- [ ] Credit notes and debit notes: match and post within the period they relate to.
- [ ] Prepayments: reclassify advance payments from AP to prepaid asset (ASC 340 / IAS 38).

---
