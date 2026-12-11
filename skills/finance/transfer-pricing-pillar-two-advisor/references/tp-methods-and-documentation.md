# Transfer Pricing Methods and Documentation

Load when: TP method selection, comparability, or BEPS Action 13 documentation and penalty questions arise.

## Part 1 — Transfer Pricing: Arm's Length Principle and Method Selection

### 1.1 Arm's Length Principle

The arm's length principle (ALP) is the international standard for pricing controlled transactions between associated enterprises. It is codified in:

- **OECD Model Tax Convention Art. 9** — "associated enterprises" definition; arm's length condition
- **OECD Transfer Pricing Guidelines (2022)** (the "Guidelines") — the primary interpretive authority
- **US IRC §482** — authorizes IRS to reallocate income/deductions to reflect arm's length result
- **UK TIOPA 2010 Part 4** — enacts the ALP for UK purposes
- **Germany § 1 Außensteuergesetz (AStG)** — domestic ALP codification

**Core principle (Guidelines §1.6):** Conditions in a controlled transaction must not differ from conditions that would apply in comparable uncontrolled transactions between independent enterprises in comparable circumstances.

### 1.2 The Five OECD Transfer Pricing Methods

| Method | Abbreviation | Description | Best For | Key Comparability Factor |
|---|---|---|---|---|
| **Comparable Uncontrolled Price** | CUP | Compares price in controlled transaction to price in comparable uncontrolled transaction | Commodity trades, simple intercompany loans, royalty rates where market comparables exist | Product/service must be highly comparable; any difference must be quantifiable |
| **Resale Price Method** | RPM | Gross margin earned by reseller in controlled transaction compared to gross margin in comparable uncontrolled transactions | Distribution entities with limited functions; no value-added processing | Functional comparability of the reseller; gross margin comparison |
| **Cost Plus Method** | CPM | Markup applied to controlled supplier's costs compared to markup in comparable uncontrolled transactions | Contract manufacturing; intercompany services | Cost base consistency; cost plus margin comparison |
| **Transactional Net Margin Method** | TNMM | Net profit indicator (NPM) of the tested party in a controlled transaction compared to NPM of comparable uncontrolled transactions | Most widely used method; appropriate when reliable gross margin comparables are unavailable | Single tested party; functional profile of tested party |
| **Profit Split Method** | PSM | Combined profit split between parties based on relative contributions | Highly integrated transactions; unique/valuable intangibles on both sides; no comparables | Contribution analysis or residual analysis; requires identifying combined profit and split factors |

**Priority hierarchy (Guidelines §2.2):** No strict hierarchy — select the "most appropriate method" based on comparability analysis. CUP is preferred when reliable comparables exist. TNMM is widely applied in practice due to data availability.

### 1.3 Comparability Analysis

Five comparability factors (Guidelines §1.36–1.72):

1. **Contractual terms** — payment terms, warranties, risk allocation
2. **Functions performed** (FAR analysis) — functions, assets, risks
3. **Characteristics of property/services** — physical features, intangible characteristics, service nature
4. **Economic circumstances** — market, geography, regulatory environment
5. **Business strategies** — market penetration, R&D, product launch

**Arm's length range (Guidelines §3.55–3.66):** Where multiple comparables exist, the arm's length result is expressed as a range. The full range is arm's length if all comparables are reliable; where reliability differs, the interquartile range (IQR) is commonly used. If the tested price falls outside the IQR, adjustment to the median is generally appropriate.


## Part 2 — BEPS Action 13: Three-Tier Documentation

### 2.1 Structure

BEPS Action 13 (finalized 2015; incorporated in Guidelines Chapter V) establishes a three-tier documentation standard:

| Tier | Document | Content | Who Files |
|---|---|---|---|
| **Master File** | Group-level TP documentation | Group's organizational structure, business description, intangibles, intercompany financial flows, financial/tax positions | MNE group; provided to each local tax authority |
| **Local File** | Entity-level TP documentation | Local entity's transactions, amounts, TP method applied, comparables analysis | Local entity; filed with or available to local tax authority |
| **Country-by-Country Report (CbCR)** | Aggregate financial data by jurisdiction | Revenue, profit/loss, tax paid/accrued, employees, assets per constituent entity jurisdiction | Ultimate parent entity (UPE); filed with UPE tax authority; exchanged via AEOI |

### 2.2 CbCR Threshold and Triggers

- **Revenue threshold:** Consolidated group revenue ≥ **€750 million** (or equivalent USD 850 million, adopted by most jurisdictions) in the immediately preceding fiscal year
- **US Form 8975:** US UPEs file with the IRS; OECD XML schema used for automatic exchange under competent authority agreements
- **Constituent entity:** Any separate legal entity (or PE) that is part of the MNE group for consolidated financial reporting purposes, or that is excluded only for size or materiality reasons

### 2.3 Penalty Protection

| Jurisdiction | Contemporaneous Documentation Requirement | Penalty Protection Threshold |
|---|---|---|
| **US** | IRC §6662(e)/(h) — contemporaneous documentation required; reasonable cause defense | Substantial valuation misstatement: ≥200%/≤50% of arm's length; gross misstatement: ≥400%/≤25% |
| **UK** | TIOPA 2010 Part 4; HMRC TP compliance guidance | Reasonable care; penalty regime under FA 2007 Sch 24 |
| **Germany** | § 90(3) AO — documentation within 60 days for extraordinary transactions | Without documentation: reversal of burden of proof; estimation; penalty surcharges |
| **India** | Section 92D IT Act; Rule 10D; Rule 10DA (master file/CbCR) | 2% penalty on transaction value for non-maintenance; 100%–300% of tax for misreporting |
| **China** | SAT Announcement 2016 No.42; contemporaneous documentation thresholds | No safe harbor; transfer pricing adjustment + interest |
