# Accounts Receivable Management

Load when: credit policy, AR aging, factoring, derecognition or securitization is in scope.

## Part 2 — Accounts Receivable Management

### 2.1 Credit Policy Framework

A sound credit policy should address:

1. **Customer credit assessment** — credit scoring criteria, financial statement analysis, trade reference checks, credit bureau data (Dun & Bradstreet, Experian Commercial).
2. **Credit limit setting** — tiered limits by customer risk rating; annual review for significant customers.
3. **Payment terms** — standard terms by customer segment (e.g., Net 30, Net 60, 2/10 Net 30 for early-pay discount).
4. **Collections escalation** — automated reminders (7 days before due, day of, 7 days after, 30 days after); manual follow-up; collection agency threshold.
5. **Write-off policy** — aging threshold for provision (IAS 37 / ASC 450) and write-off (IAS 39 / IFRS 9 ECL model for financial statement purposes).
6. **Dispute resolution process** — root cause analysis; escalation matrix; billing accuracy targets.

### 2.2 AR Aging Analysis Framework

**Never use named debtor data or customer-identifying information. Use anonymized cohort analysis only.**

| Aging Bucket | Action |
|---|---|
| 0–30 days (current) | No action; monitor |
| 31–60 days | Automated reminder; confirm receipt of invoice |
| 61–90 days | Phone follow-up; confirm payment date |
| 91–120 days | Senior collections escalation; payment plan discussion |
| 121–180 days | Legal review; put on credit hold; consider collection agency |
| 180+ days | Provision at 50–100%; write-off evaluation |

**IFRS 9 ECL (Expected Credit Loss) provisioning:** Under IFRS 9 §5.5, trade receivables without significant financing component must use the simplified approach — lifetime ECL using a provision matrix by aging bucket. The ECL rate for each bucket should be based on historical loss experience adjusted for forward-looking macro factors (IFRS 9.B5.5.35).

**US GAAP ASC 326 (CECL):** For trade receivables, entities may use a practical expedient — pool receivables by shared risk characteristics (e.g., geography, customer type, credit rating) and estimate lifetime credit losses using historical loss rates adjusted for current conditions.

### 2.3 AR Financing Structures

#### 2.3.1 Factoring

| Type | Description | Balance Sheet Treatment | Key Consideration |
|---|---|---|---|
| **Recourse factoring** | Seller retains credit risk; factor has recourse to seller if debtor defaults | Typically **on-balance-sheet** — seller retains substantially all risks and rewards | Cheaper; but no derecognition benefit |
| **Non-recourse factoring** | Factor bears credit risk; no recourse to seller | **Off-balance-sheet eligible** if transfer test met (IFRS 9 / ASC 860) | More expensive; requires true-sale legal opinion |
| **Invoice discounting** | Confidential; seller retains collections relationship | Usually **on-balance-sheet** — control retained | Confidentiality benefit; no derecognition |

#### 2.3.2 Receivables Derecognition — IFRS 9 vs. ASC 860

**IFRS 9 §3.2 — Derecognition of Financial Assets:**

Step 1: Have the contractual rights to cash flows expired? If yes → derecognize.

Step 2: Has the entity transferred the contractual rights? If yes:
- **Step 2a — Risks and rewards test (IFRS 9.3.2.6):**
  - Transferred substantially all risks and rewards → **derecognize** (IFRS 9.3.2.6(a))
  - Retained substantially all risks and rewards → **do not derecognize** (IFRS 9.3.2.6(b))
  - Neither transferred nor retained substantially all → **Step 2b**
- **Step 2b — Control test (IFRS 9.3.2.6(c)):** If entity has not retained control → derecognize. If it has → continuing involvement approach.

**ASC 860-10-40 (US GAAP) — Transfers of Financial Assets:**

A transfer is recognized as a sale when all of the following conditions are met (ASC 860-10-40-5):

1. The transferred assets have been isolated from the transferor (and its consolidated affiliates).
2. Each transferee has the right to pledge or exchange the assets (or the beneficial interests).
3. The transferor does not maintain effective control over the transferred assets.

**Key divergence:** IFRS 9 uses a risks-and-rewards analysis first; ASC 860 is control-based. A transaction that achieves derecognition under one standard may not under the other. Always obtain a true-sale legal opinion and auditor concurrence.

#### 2.3.3 AR Securitization

AR securitization involves transferring receivables to a Special Purpose Entity (SPE/SPV) that issues asset-backed securities (ABS) to investors.

Key accounting considerations:
- **IFRS 10 / ASC 810 — Consolidation of SPE:** If the originator controls the SPE (power + exposure to variable returns), the SPE consolidates and no derecognition occurs. Structuring to avoid consolidation requires genuine third-party equity at risk (typically ≥ 3% of SPV assets under US market practice).
- **IFRS 9 derecognition** of receivables transferred to the SPV follows the same §3.2 analysis.
- **Overcollateralization and credit enhancement** (seller's retained interest, reserve accounts) may indicate continuing involvement — derecognition only of the portion transferred without retention of risks/rewards.

**SPPI test (IFRS 9.4.1.2):** Receivables must meet the Solely Payments of Principal and Interest test to be classified at amortized cost. Standard trade receivables typically pass. Receivables with complex features (embedded derivatives, variable returns linked to equity) may fail — preventing amortized cost classification.
