# Regulatory Framework and Hedge Types

Load when: you need the governing standards, the three hedge types, or instrument and hedged-item eligibility.

## Part 1: Regulatory Framework Overview

### Primary Standards

| Standard | Jurisdiction | Hedge Accounting Scope |
|---|---|---|
| ASC 815 | US GAAP | Fair value hedges, cash flow hedges, net investment hedges; embedded derivatives (ASC 815-15) |
| IFRS 9 (Chapter 6) | IFRS jurisdictions | Fair value hedges, cash flow hedges, net investment hedges; IAS 39 macro hedge carve-out via IAS 39.81A |
| IAS 39 | Legacy IFRS (replaced by IFRS 9 for most; retained as macro hedge option) | Same three hedge types; stricter bright-line effectiveness tests (80–125%) |
| German HGB §254 | German statutory | Bewertungseinheit (valuation unit) — specific rules for hedge accounting under German commercial law |
| JGAAP ASBJ No.10 | Japan statutory | Deferral hedge accounting; allocation method; special treatment for interest rate swaps |
| CAS 24 | Chinese GAAP | Broadly converged with IFRS 9 since 2017 revision |
| Ind AS 109 | Indian GAAP | Identical to IFRS 9 Chapter 6 |

Official documentation:
- ASC 815: https://asc.fasb.org/815
- IFRS 9: https://www.ifrs.org/content/dam/ifrs/publications/html-standards/english/2024/issued/ifrs9.html
- IAS 39: https://www.ifrs.org/content/dam/ifrs/publications/html-standards/english/2024/issued/ias39.html
- HGB: https://www.gesetze-im-internet.de/hgb/
- ASBJ: https://www.asb.or.jp/en/accounting_standards/accounting_standards/
- Ind AS: https://www.icai.org/post/indian-accounting-standards

---

## Part 2: The Three Hedge Types

### 2.1 Fair Value Hedge

**Definition**: A hedge of the exposure to changes in the fair value of a recognized asset, recognized liability, or an unrecognized firm commitment (or a component thereof), attributable to a particular risk.

**Accounting treatment**:

| Element | ASC 815 | IFRS 9 |
|---|---|---|
| Hedging instrument | Remeasured at fair value; gain/loss in P&L | Remeasured at fair value; gain/loss in P&L |
| Hedged item | Adjusted for fair value changes attributable to hedged risk (basis adjustment) | Adjusted for fair value changes attributable to hedged risk (basis adjustment) |
| Net P&L effect | Offset of gain/loss on instrument vs. basis adjustment — only hedge ineffectiveness flows through P&L | Same; ineffectiveness only in P&L |
| Basis adjustment amortization | Amortized over remaining life when hedge is discontinued | Amortized over remaining life when hedge is discontinued |

**Key difference**: ASC 815 introduced the "last-of-layer" (now "portfolio layer") method allowing partial-term hedges of closed portfolios of prepayable financial assets (ASC 815-20-25-12A). IFRS 9 has no direct equivalent.

**Firm commitment**: A firm commitment can be a hedged item for fair value hedges under both ASC 815 (ASC 815-20-25-15) and IFRS 9 (IFRS 9.6.5.4). Under ASC 815, a firm commitment that is subsequently recognized is removed from the hedged item designation; under IFRS 9 the basis adjustment is applied when the asset/liability arising from the firm commitment is recognized.

### 2.2 Cash Flow Hedge

**Definition**: A hedge of the exposure to variability in cash flows that is attributable to a particular risk associated with a recognized asset, liability, or highly probable forecast transaction (or a component thereof).

**Accounting treatment**:

| Element | ASC 815 | IFRS 9 |
|---|---|---|
| Effective portion of gain/loss on instrument | Recognized in OCI (accumulated in AOCI) | Recognized in OCI (accumulated in hedging reserve — "cash flow hedge reserve") |
| Ineffective portion | Immediately to P&L | Immediately to P&L |
| Reclassification from OCI to P&L | When hedged transaction affects P&L (or when it results in recognition of a non-financial asset/liability — basis adjustment option) | Same; basis adjustment applies when hedged item is a non-financial asset or liability (IFRS 9.6.5.11) |
| Forecast transaction no longer expected | Reclassify all deferred AOCI to P&L immediately (ASC 815-30-40-5) | Reclassify immediately to P&L (IFRS 9.6.5.12(b)) |

**Highly probable threshold**: ASC 815 uses "probable" (same as "more likely than not" — >50% but in practice treated as high probability). IFRS 9 uses "highly probable" (consistently interpreted as substantially higher than probable, often approximately 90%+ by practitioners).

**Basis adjustment (non-financial items)**: Both standards allow (and IFRS 9 requires for non-financial items) a basis adjustment — the deferred OCI amount is included in the initial carrying amount of the acquired asset or assumed liability rather than being reclassified to P&L.

### 2.3 Net Investment Hedge

**Definition**: A hedge of the foreign currency exposure of a net investment in a foreign operation (as defined in IAS 21 / ASC 830-30).

**Accounting treatment**:

| Element | ASC 815 | IFRS 9 / IAS 21 |
|---|---|---|
| Effective portion of gain/loss | Recorded in OCI (CTA — cumulative translation adjustment) | Recorded in OCI (translation reserve) |
| Ineffective portion | P&L | P&L |
| Reclassification to P&L | Upon disposal or partial disposal of the foreign operation | Upon disposal or partial disposal of the foreign operation |
| Hedging instrument eligibility | Derivative or non-derivative monetary instrument | Derivative or non-derivative monetary instrument (IFRS 9.6.5.13) |

**Key ASC 815 rule**: The hedging instrument must be denominated in the functional currency of the foreign operation being hedged, or the domestic currency of the reporting entity. ASC 815-20-25-67 and 25-68.

**IFRS 9 rule**: The hedging instrument can be held by any entity within the consolidated group, not only the parent. This provides greater flexibility versus ASC 815. (IFRS 9.6.5.13 and related IFRS 9.BC6.355–BC6.362 basis for conclusions.)

---

## Part 3: Hedging Instrument and Hedged Item Eligibility

### 3.1 Hedging Instrument Eligibility

| Instrument Type | ASC 815 | IFRS 9 |
|---|---|---|
| Derivative measured at fair value through P&L | Eligible (general rule) | Eligible (general rule) |
| Non-derivative financial asset/liability | Eligible **only** for hedges of foreign currency risk | Eligible **only** for hedges of foreign currency risk (IFRS 9.6.2.2) |
| Written option (as hedging instrument) | Eligible **only** if net sold option position (i.e., premium received ≥ premium paid) — ASC 815-20-25-94 | Eligible only if purchased option; written option generally not eligible (IFRS 9.B6.2.4) unless it offsets a purchased option (net) |
| Proportion of a derivative | Eligible (percentage of notional) — ASC 815-20-25-78 | Eligible (IFRS 9.6.2.4) |
| Combination of instruments | Eligible — ASC 815-20-25-75 | Eligible (IFRS 9.6.2.5) |
| Intragroup derivatives | Not eligible in consolidated statements | Not eligible in consolidated statements (IFRS 9.6.2.3) |

### 3.2 Hedged Item Eligibility

| Hedged Item Type | ASC 815 | IFRS 9 |
|---|---|---|
| Recognized financial asset/liability | Eligible | Eligible |
| Firm commitment | Eligible (fair value hedge only, unless FX risk) | Eligible (IFRS 9.6.3.2) |
| Forecast transaction | Eligible (cash flow hedge) | Eligible (IFRS 9.6.3.3) |
| Net investment in foreign operation | Eligible | Eligible |
| Risk component of non-financial item | Eligible only for FX and commodity price risk components | Eligible if separately identifiable and reliably measurable (IFRS 9.6.3.7(a)) — broader than ASC 815 |
| Aggregated exposure (derivative + hedged item combined) | Not eligible | Eligible under IFRS 9.6.3.4 — IFRS 9 unique feature |
| Layer component of a portfolio | "Portfolio layer" method (ASC 815-20-25-12A) | Not directly equivalent; IFRS 9 has a "layer of a nominal amount" concept (IFRS 9.B6.3.19) |
| Net position | Generally not eligible | Eligible under specific conditions (IFRS 9.6.6) for groups of items |

---
