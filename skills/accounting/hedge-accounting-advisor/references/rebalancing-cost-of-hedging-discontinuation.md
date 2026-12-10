# Rebalancing, Cost of Hedging and Discontinuation

Load when: the question involves IFRS 9 rebalancing, cost-of-hedging, or discontinuation rules.

## Part 6: IFRS 9 Rebalancing (No ASC 815 Equivalent)

### 6.1 What Triggers Rebalancing

Rebalancing is required under IFRS 9 when the hedge ratio needs to be adjusted because:
- The ratio between the quantity of hedging instrument and the quantity of hedged item has changed due to changes in the underlying relationship (e.g., the commodity price behavior changes)
- The risk management objective is **unchanged** — only the ratio needs adjustment

**IFRS 9.B6.5.7**: Rebalancing does not apply when the entity adjusts the hedge ratio for risk management reasons unrelated to the economics (e.g., gaming the hedge ratio to avoid recognizing ineffectiveness). The standard explicitly prohibits rebalancing that would adjust the ratio away from the one actually used.

### 6.2 How Rebalancing Works

When rebalancing by **increasing the hedging instrument**:
1. Continue accounting for the unchanged portion as before
2. Treat the additional quantity as a new hedge, recognized at current fair value (no prior AOCI reclassification)
3. The hedge ratio becomes the new combined ratio

When rebalancing by **decreasing the hedging instrument**:
1. Continue accounting for the remaining unchanged portion as before
2. The removed portion of the hedging instrument is accounted for separately (fair value through P&L from that point)
3. The associated AOCI balance for the discontinued portion is reclassified based on whether the hedged transaction is still expected to occur

When rebalancing by **decreasing the hedged item**:
1. The hedge ratio decreases in the hedged item direction
2. The portion no longer part of the hedge is subject to discontinuation rules for that portion only

### 6.3 ASC 815 — No Rebalancing Concept

ASC 815 does not have a rebalancing concept. If the hedge ratio drifts from the documented ratio, the entity must:
- Discontinue the hedge relationship, and
- Redesignate a new hedge relationship (or redesignate with new terms)

This is a significant practical difference from IFRS 9 in multi-period hedging programs.

---

## Part 7: Cost-of-Hedging Approach (IFRS 9 Only)

### 7.1 Scope — IFRS 9.6.5.15–6.5.16

The cost-of-hedging approach applies to two specific components:
1. **Time value of options** (IFRS 9.6.5.15): When only the intrinsic value of an option is designated as the hedging instrument, the change in time value is deferred in OCI (the "costs of hedging" reserve)
2. **Forward element of forward contracts** (IFRS 9.6.5.16): When only the spot element of a forward contract is designated, the change in forward points (forward element) is deferred in OCI

### 7.2 Aligned vs. Transaction-Related Hedges

| Hedge Type | Time Value / Forward Points Treatment |
|---|---|
| **Transaction-related** hedge (hedging a forecast transaction or firm commitment that results in recognition of a non-financial item) | Deferred in OCI → included in the initial cost/carrying amount of the non-financial item (basis adjustment) when it is recognized |
| **Time-period-related** hedge (hedging a financial item, or hedging on a time-period basis such as a commodity price risk over rolling periods) | Deferred in OCI → amortized to P&L over the period of the hedge on a rational basis (straight-line or other systematic method) |

### 7.3 ASC 815 — No Direct Equivalent

ASC 815 does not have the cost-of-hedging concept. Under ASC 815:
- If only the intrinsic value of an option is designated, the excluded component (time value) is recognized in P&L immediately (ASC 815-20-25-83)
- **Alternatively** (post-ASU 2017-12): The excluded component can be recognized in OCI and reclassified to P&L on a systematic basis (the "amortization approach" under ASC 815-20-25-83A–83C). This is similar in effect to IFRS 9's cost-of-hedging but is structured differently.

**Key difference**: IFRS 9 requires the entity to separately identify whether the hedge is transaction-related or time-period-related and applies different reclassification mechanics accordingly. ASC 815's amortization approach is simpler — always amortize to P&L.

---

## Part 8: Discontinuation Rules

### 8.1 Mandatory Discontinuation (Both Standards)

Both ASC 815 and IFRS 9 require discontinuation when:
- The hedging instrument expires, is sold, terminated, or exercised (and a replacement or rollover is not part of the documented hedging strategy)
- The hedge no longer meets the effectiveness criteria

### 8.2 Voluntary Discontinuation

| Standard | Voluntary Discontinuation |
|---|---|
| ASC 815 | **Permitted at any time** — the entity may voluntarily de-designate a qualifying hedge relationship (ASC 815-20-40-1) |
| IFRS 9 | **Prohibited** if the hedge still qualifies — IFRS 9.6.5.6 explicitly prohibits voluntary discontinuation of a qualifying hedge. An entity **may** choose not to apply hedge accounting from inception, but once designated and qualifying, it cannot be voluntarily discontinued |

**Practical implication**: Under IFRS 9, if an entity wishes to stop applying hedge accounting, it must either:
(a) Change its risk management objective (which is the trigger for mandatory discontinuation), or
(b) Restructure the hedge so it no longer qualifies

This is a fundamental difference from ASC 815 and creates strategic differences in hedge program design.

### 8.3 Accounting on Discontinuation — Cash Flow Hedges

| Scenario | ASC 815 | IFRS 9 |
|---|---|---|
| Hedged transaction still expected to occur | Deferred AOCI remains and is reclassified when transaction occurs | Deferred OCI remains and reclassified when transaction occurs (IFRS 9.6.5.12(a)) |
| Hedged transaction no longer expected | Deferred AOCI reclassified immediately to P&L | Deferred OCI reclassified immediately to P&L (IFRS 9.6.5.12(b)) |

### 8.4 Accounting on Discontinuation — Fair Value Hedges

The basis adjustment on the hedged item (accumulated fair value changes) remains on the balance sheet and is amortized over the remaining life of the hedged item. Under ASC 815 (ASC 815-25-40-1) and IFRS 9 (IFRS 9.6.5.10), this amortization uses the effective interest method.

---
