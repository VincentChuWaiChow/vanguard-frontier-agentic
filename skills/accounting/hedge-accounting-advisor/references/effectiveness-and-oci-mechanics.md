# Effectiveness Testing and OCI Mechanics

Load when: you are assessing effectiveness tests or the OCI and P&L mechanics by hedge type.

## Part 4: Effectiveness Testing

### 4.1 ASC 815 — Effectiveness Requirements

**Quantitative threshold**: The hedge must demonstrate that actual results will be within the 80–125% range (the "offset ratio") — ASC 815-20-25-80.

**Methods permitted under ASC 815**:

| Method | Description | Applicability |
|---|---|---|
| Dollar-offset (cumulative or period-by-period) | Compare cumulative fair value changes of instrument vs. hedged item | Most hedges |
| Regression analysis | Statistical method demonstrating high correlation | Interest rate, FX, commodity |
| Hypothetical derivative method | Compare actual derivative to a "perfect" hypothetical derivative | Common for interest rate swaps |
| Long-haul method (interest rate swaps) | Full quantitative assessment each period | Interest rate swaps |
| Short-cut method (interest rate swaps) | Assume perfect effectiveness when specific criteria met (ASC 815-20-25-100 to 25-116) | Interest rate swaps on floating-rate debt meeting strict criteria |
| Critical-terms-match | Assume perfect effectiveness for FX hedges on firm commitments (ASC 815-20-25-129) | FX forward contracts matching terms of firm commitment |

**Short-cut method criteria** (ASC 815-20-25-102): The notional matches the principal of the hedged debt, the swap's floating rate matches the hedged item's index, the swap repricing dates match the debt, no floor/cap asymmetry exists, no prepayment risk on the debt, and the fair value of the swap at inception is zero.

**Prospective vs. retrospective testing**: Both are required under legacy ASC 815. Post-2017 ASU 2017-12 amendments streamlined this — retrospective quantitative testing is no longer required if the entity uses a quantitative prospective test.

### 4.2 IFRS 9 — Effectiveness Requirements

**No bright-line threshold**: IFRS 9 replaced the 80–125% test with three qualitative and quantitative criteria (IFRS 9.6.4.1):

1. **Economic relationship**: There is an economic relationship between the hedging instrument and the hedged item — the hedge ratio makes economic sense.
2. **Credit risk does not dominate**: The effect of credit risk does not dominate the value changes resulting from the economic relationship.
3. **Hedge ratio**: The hedge ratio of the hedging relationship is the same as that resulting from the quantity of the hedging instrument actually used and the quantity of the hedged item actually being hedged (IFRS 9.B6.4.9).

**Effectiveness assessment methods** (IFRS 9 does not prescribe specific methods; commonly used):
- Dollar offset
- Regression analysis
- Hypothetical derivative

**Rebalancing**: When the hedge ratio changes due to changes in the relationship (but the risk management objective remains unchanged), IFRS 9 requires rebalancing rather than discontinuation (IFRS 9.6.5.5 and B6.5.7–B6.5.21). See Part 6 below.

### 4.3 Comparison Table — Effectiveness Testing

| Criterion | ASC 815 | IFRS 9 |
|---|---|---|
| Quantitative threshold | 80–125% offset ratio | None (principles-based economic relationship test) |
| Prospective test required | Yes | Yes |
| Retrospective test required | No (post-ASU 2017-12) | No |
| Method prescribed | No (multiple permitted) | No (entity chooses; must be documented) |
| Rebalancing required when ratio drifts | No — discontinue or redesignate | Yes — rebalance (discontinuation only if risk objective changes) |
| Credit risk dominance test | Not explicitly stated as a criterion | Explicit criterion (IFRS 9.6.4.1(b)) |

---

## Part 5: OCI Mechanics by Hedge Type

### 5.1 Fair Value Hedge — OCI Mechanics

Fair value hedges do **not** use OCI for the effective portion. Both the hedging instrument gain/loss and the hedged item basis adjustment flow through P&L. The only OCI impact arises from:
- **Cost of hedging** (options time value, forward points) if the entity elects the cost-of-hedging approach under IFRS 9 (see Part 7).
- **Equity method investees**: If the hedged item is equity-method investment, OCI treatment may apply in specific circumstances.

### 5.2 Cash Flow Hedge — OCI Mechanics

**Effective portion — recognized in OCI**:

The lower of (a) the cumulative gain/loss on the hedging instrument since inception of the hedge, and (b) the cumulative change in fair value (present value of cash flows) of the hedged item since inception.

**Ineffective portion — recognized immediately in P&L**:

Any excess of the gain/loss on the hedging instrument over the movement in the hedged item (over-hedging) is P&L immediately.

**Reclassification from OCI (AOCI under ASC 815 / cash flow hedge reserve under IFRS 9)**:

- When the hedged forecast transaction affects P&L (e.g., variable interest expense recognized, hedged sale recognized as revenue) → reclassify from OCI to same P&L line
- When hedged transaction results in recognition of a non-financial asset/liability → either reclassify to P&L when asset/liability affects P&L, OR adjust the basis of the asset/liability by the deferred OCI amount (basis adjustment method)
- If forecast transaction is no longer expected to occur → reclassify entire deferred OCI balance immediately to P&L

**Line item presentation**: Under both ASC 815 and IFRS 9, the reclassified OCI must be presented in the same line item as the hedged item (e.g., revenue, cost of goods sold, interest expense). This is a key disclosure and presentation requirement.

### 5.3 Net Investment Hedge — OCI Mechanics

**Effective portion → CTA / Translation Reserve (OCI)**:
- Recorded in OCI alongside the foreign operation's translation adjustment
- Remains in OCI until disposal or partial disposal of the foreign operation

**Recycling on disposal**:
- ASC 815 (ASC 830-30-40-1): Full CTA is reclassified to P&L on disposal (including CTA on the hedging instrument)
- IFRS 9 / IAS 21: Translation reserve reclassified to P&L on disposal of foreign operation

**Partial disposal**:
- ASC 815 (ASC 830-30-40-1A): Proportionate CTA reclassified to P&L on partial disposal
- IFRS 9 / IAS 21.48C: Proportionate translation reserve reclassified on partial disposal only when it results in loss of control

---
