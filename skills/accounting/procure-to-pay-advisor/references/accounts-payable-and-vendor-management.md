# Accounts Payable and Vendor Management

Load when: the question involves invoice validation, discounts, supply chain financing or vendor master controls.

## Part 3: Accounts Payable Accounting

### Invoice Validation

Standard AP invoice validation steps:

1. Three-way match confirmation (PO, GRN, invoice).
2. Duplicate invoice check (same vendor, same invoice number, same amount — any two of three match = hold for review).
3. Vendor master verification (correct bank details, active status, no debarment flags).
4. VAT/GST validity (invoice number format, supplier tax registration, correct rate applied).
5. Currency and payment terms confirmation.
6. Approval routing per delegation of authority matrix.

### Early Payment Discounts — Net Method vs. Gross Method

**Gross method (default US practice):**
- Record payable at full invoice amount.
- Discount taken credited to "Purchase Discounts" income at payment date.
- Standard: ASC 310-10-35-2 (gross recording is acceptable).

**Net method:**
- Record payable net of expected discount (e.g., 2/10 net 30 → record at 98%).
- If discount not taken, debit "Discounts Lost" (financing cost).
- Standard: ASC 310-10-35-3 (net method preferred by some theorists as it reflects economic substance).

**IFRS approach (IFRS 9 / IAS 39):**
- Trade payables at amortised cost (IFRS 9.4.2.1).
- For short-term payables (< 1 year), discount effect is typically immaterial → record at transaction price.
- Early payment discounts reduce the carrying amount of the payable; discounts not taken increase interest cost.
- Source: IFRS 9.B5.1.1 — short-term receivables/payables at invoice amount if effect of discounting is immaterial.

**German HGB (§253 HGB):**
- Record at settlement amount (Erfüllungsbetrag).
- Skonto (cash discount) deducted from cost of asset/inventory if taken.

### Dynamic Discounting and Supply Chain Financing

**Dynamic discounting**: buyer offers early payment at variable discount rates calculated on a sliding scale tied to days-early. The earlier the payment, the higher the discount captured. These programs are typically funded from the buyer's own cash — no reclassification from AP required.

**Supply chain financing / reverse factoring**: A bank or financial intermediary pays the supplier early; the buyer repays the bank at the original invoice maturity (or extended terms). This can alter the classification of the payable:

**IFRS IC Agenda Decision (November 2020) — key conclusions:**
- If the terms of the arrangement are substantially different from normal trade payables (e.g., extended payment terms beyond normal commercial terms, bank acts as principal rather than agent), the liability should be reclassified from **trade payables** to **borrowings** on the balance sheet.
- "Substantially modified" indicators: extended payment terms compared to peer entities; arrangement is contingent on the buyer's relationship with the bank rather than the supplier relationship; the supplier's claim is discharged upon bank payment (novation).
- Source: IFRS IC Update November 2020 — https://www.ifrs.org/news-and-events/updates/ifric/2020/ifric-update-november-2020/

**US GAAP (ASC 470-10-45):**
- No specific standard equivalent to the IFRS IC decision.
- Indicators that a supply chain finance arrangement constitutes a financing arrangement (and should be classified as short-term debt rather than AP):
  - Extended payment terms significantly beyond industry norms.
  - Buyer negotiated the arrangement with the bank directly.
  - Buyer provides payment guarantee to the bank.
  - Terms are linked to the buyer's credit standing, not the supplier's.
- Source: ASC 470-10-45; ASU 2022-04 (Supplier Finance Program disclosures, effective for fiscal years beginning after December 15, 2022).

**Disclosure — ASU 2022-04 (US GAAP)**:
Entities must disclose: key terms of supplier finance programs, outstanding amount at period end, balance sheet line where the liability is presented, and rollforward of activity.

---

## Part 4: Vendor Management

### Vendor Master Controls

Critical controls over the vendor master file:

| Control Area | Risk Mitigated | Key Control |
|---|---|---|
| New vendor creation | Ghost vendor / fictitious supplier | Dual approval for new vendor setup; independent verification of bank details |
| Bank account changes | Payment diversion fraud | Segregated approval (cannot be changed by AP processor); callback verification to vendor using number on file — not number provided in change request |
| Duplicate vendor detection | Duplicate payment | System-level duplicate check (same name + TIN; same address + bank account) |
| Vendor deactivation | Payments to unapproved vendors | Periodic review and deactivation of vendors with no activity in prior 12 months |
| Vendor master reconciliation | Unauthorized changes | Monthly comparison of vendor master change log against approved change requests |

### 1099/1042-S (United States)

**Form 1099-MISC / 1099-NEC**: Required for US persons receiving $600+ in a calendar year for services (non-employees), rent, prizes, or other income. Filed with IRS by January 31 of following year. Backup withholding (24%) required if vendor fails to provide TIN (Form W-9).

**Form 1042-S**: Required for payments to foreign persons (non-US tax residents) subject to US withholding tax. Chapter 3 (portfolio interest, dividends, royalties) and Chapter 4 (FATCA) withholding rules apply. Filed by March 15 of following year.

**Source**: IRS Publication 15-B; IRS Instructions for Forms 1099, 1042-S.

### GDPR — Vendor Data Retention

Under EU GDPR Article 17 (Right to Erasure) and Article 5(1)(e) (Storage Limitation):
- Vendor data (contact persons, personal email addresses) should not be retained beyond the period necessary for the commercial relationship plus applicable statutory limitation period.
- Financial records (invoices, payment confirmations) must be retained for statutory periods (e.g., 10 years in Germany — §257 HGB; 7 years in the UK — Companies Act 2006; 7 years in the US — IRS requirements).
- Vendor personal data in the vendor master should be anonymized or deleted once the retention period expires, while retaining the transaction records themselves.

---
