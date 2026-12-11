# Boundary Resolution

Load when: two accounting domains overlap and routing is ambiguous.

## Boundary Resolution

Closely related domains have explicit ownership rules to prevent cross-routing:

| Question shape | Correct domain | Notes |
|---|---|---|
| Hedge mechanics — designating hedges, effectiveness testing, OCI deferral, hedge documentation | `hedge-accounting` (ASC 815 / IFRS 9) | FX *exposure* strategy and treasury liquidity belong to the **Finance Maestro's treasury-liquidity agent**, not here |
| Financial statement currency translation, CTA computation, functional vs. presentation currency, remeasurement | `fx-translation` (ASC 830 / IAS 21) | If the question is about *hedging* FX risk (i.e., cash flow hedge on a foreign-currency exposure), route to `hedge-accounting` instead |
| Pillar Two top-up tax deferred tax, GloBE deferred tax, IAS 12 / ASC 740 income tax provision | `tax-provision` | The phrase "Pillar Two deferred tax" is owned exclusively by this domain; do not route to `fx-translation` or `consolidation-intercompany` |
| FX liquidity, cash hedging strategy, FX risk appetite, treasury policy | **Finance Maestro — treasury-liquidity agent** | Out of scope for the Accounting Maestro entirely |

**Summary of the three most common boundary errors and their correct resolution:**

1. **Hedge vs. FX-translation:** A question about *how to translate* subsidiary financials → `fx-translation`. A question about *designating and testing a hedge instrument* → `hedge-accounting`.
2. **Pillar Two vs. consolidation:** Pillar Two deferred tax is an income-tax provision question → `tax-provision`, even when it arises in a multi-entity consolidation context.
3. **FX exposure strategy vs. hedge mechanics:** Treasury deciding *whether* to hedge an FX exposure belongs to the Finance Maestro; *accounting for* the hedge relationship belongs to `hedge-accounting`.
