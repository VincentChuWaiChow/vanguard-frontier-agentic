# Embedded Derivatives and Local GAAP

Load when: the question involves embedded derivatives or HGB, JGAAP, CAS 24 or Ind AS 109 treatment.

## Part 9: Embedded Derivatives

### 9.1 ASC 815-15 — Embedded Derivatives

**Bifurcation requirement**: An embedded derivative must be bifurcated from the host contract and accounted for separately at fair value through P&L if all three criteria are met (ASC 815-15-25-1):
1. The economic characteristics and risks of the embedded derivative are not clearly and closely related to the host contract
2. The hybrid instrument is not already measured at fair value with changes in P&L
3. A separate instrument with the same terms would be a derivative

**Common examples requiring bifurcation**:
- Equity-indexed debt (returns tied to equity index — not clearly and closely related to a debt host)
- Credit-linked notes where the credit risk underlying is different from the issuer's credit risk
- Foreign currency-denominated debt held by an entity for which the currency is not functional or widely used (unless the currency is the functional currency of either party, or widely used in commerce for the specific type of transaction)

**Exception for FX**: ASC 815-15-15-9 provides a broad exception for contracts that require payment in a currency that is the functional currency of either party OR a currency commonly used in contracts of the same type.

### 9.2 IFRS 9.4.3 — Embedded Derivatives

**General rule**: Under IFRS 9, the embedded derivative concept primarily applies to **financial liabilities** and non-financial host contracts. For **financial assets**, IFRS 9 applies the SPPI test (solely payments of principal and interest) to the hybrid instrument as a whole — if the hybrid fails SPPI, the entire instrument is measured at fair value through P&L (IFRS 9.4.1.2A). No bifurcation for financial asset hybrids.

**For financial liabilities and non-financial hosts** (IFRS 9.4.3.3): Bifurcation required if:
1. Economic characteristics of the embedded derivative are not closely related to the host
2. A separate instrument with the same terms would be a derivative
3. The hybrid is not measured entirely at FVTPL

**Key difference**: IFRS 9 eliminated bifurcation for financial asset hybrids — the entire instrument is measured at FVTPL if the hybrid fails SPPI. ASC 815 retains bifurcation for financial asset hybrids.

---

## Part 10: Local GAAP Treatments

### 10.1 German HGB — §254 Bewertungseinheit (Valuation Unit)

**Basis**: German Commercial Code (Handelsgesetzbuch), §254 HGB, introduced by BilMoG (Bilanzrechtsmodernisierungsgesetz) in 2009.

**Concept**: A Bewertungseinheit allows the entity to offset fair value changes of hedging instruments and hedged items within a designated "valuation unit," preventing recognition of unrealized losses on the hedging instrument alone (consistent with the HGB imparity principle).

**Conditions** (§254 HGB):
- Offsetting relationship must exist between the financial risks of the hedged item and hedging instrument
- Hedge must be documented and demonstrate effectiveness (similar in concept to IFRS 9 but no specific effectiveness test prescribed)
- The Bewertungseinheit must be dissolved when the hedging relationship terminates

**Hedge types permitted**: §254 HGB applies to fair value hedges of existing positions and cash flow hedges of forecast transactions. Net investment hedges are addressed in §308a HGB in the context of consolidated financial statements.

**Contrast with IFRS 9**: Under HGB, the base principle (Niederstwertprinzip / imparity) would require recognizing an unrealized loss on an out-of-the-money derivative immediately. The Bewertungseinheit suspends this requirement for the hedged portion. Unlike IFRS 9, there is no OCI mechanism in HGB — the offsetting effect is achieved by simply not recognizing the valuation movements in the income statement to the extent they offset.

**Disclosure**: §285 Nr. 23 HGB requires disclosure of the type, scope, and purpose of Bewertungseinheiten in the notes.

Source: https://www.gesetze-im-internet.de/hgb/

### 10.2 JGAAP — ASBJ Statement No. 10 (Deferral Hedge)

**Basis**: Accounting Standard for Financial Instruments, ASBJ Statement No. 10 (originally issued 1999, revised multiple times; current version effective from fiscal years beginning on or after April 1, 2022 for most provisions).

**Three permitted methods**:

| Method | Description | Applicability |
|---|---|---|
| **Deferral hedge** (繰延ヘッジ) | Gains/losses on hedging instrument deferred in net assets (OCI equivalent) until recognized | General method for qualifying hedges |
| **Fair value hedge** (時価ヘッジ) | Fair value changes of both hedging instrument and hedged item recognized in P&L | Only for financial assets/liabilities measured at fair value |
| **Allocation method** (振当処理) | Special treatment for interest rate swaps and currency swaps meeting strict criteria; net amounts recognized | Interest rate swaps; currency swaps on foreign currency debt |

**Allocation method (振当処理)** for interest rate swaps — requires:
- Notional matches the principal
- Swap tenor matches the hedged debt tenor
- Fixed/floating match
- No net settlement provisions inconsistent with the hedged item

When the allocation method is applied, the interest rate swap is not remeasured at fair value; instead, net interest settlements are recognized as an adjustment to interest expense. Similar in economic effect to the ASC 815 short-cut method.

**Effectiveness testing**: JGAAP requires hedge effectiveness documentation. The standard broadly requires that hedging relationships be effective — no specific 80–125% bright-line applies, but the concept of offsetting is required.

Source: https://www.asb.or.jp/en/accounting_standards/accounting_standards/

### 10.3 CAS 24 — Chinese Accounting Standards for Enterprises No. 24 (Hedging)

**Basis**: Ministry of Finance CAS No. 24, revised in 2017 to converge with IFRS 9 Chapter 6.

**Substantive alignment with IFRS 9**: CAS 24 (2017 revision) closely follows IFRS 9.6 with the same three hedge types, same qualifying criteria (economic relationship, no credit risk dominance, appropriate hedge ratio), and similar OCI mechanics.

**Key differences from IFRS 9**:
- Macro hedge / portfolio hedge: CAS 24 does not adopt IAS 39 macro hedge carve-out
- Time value of options / forward points: CAS 24 incorporates cost-of-hedging concepts broadly consistent with IFRS 9.6.5.15–16
- Regulatory environment: Application requires compliance with MOF guidance; listed A-share companies follow CSRC disclosure requirements

Source: http://www.mof.gov.cn/

### 10.4 Ind AS 109 — Indian Accounting Standards 109

**Basis**: Ministry of Corporate Affairs, Ind AS 109, effective for annual periods beginning on or after April 1, 2018 for listed companies and certain other entities.

**Identical to IFRS 9**: Ind AS 109 is word-for-word identical to IFRS 9 for hedge accounting (Chapter 6). All IFRS 9 guidance on hedge types, eligibility, effectiveness testing, rebalancing, cost of hedging, and discontinuation applies without modification.

**Notable Ind AS context**:
- Reserve Bank of India (RBI) regulations govern which instruments can be used as hedges by regulated entities (banks, NBFCs) — these regulatory constraints exist outside Ind AS 109
- SEBI regulations may impose additional disclosure requirements for listed entities
- Ind AS 109 carve-out: India adopted IFRS 9 with a carve-out for the classification and measurement of certain financial assets (not for hedge accounting)

Source: https://www.icai.org/post/indian-accounting-standards

---
