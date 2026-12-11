---
name: treasury-liquidity-advisor
description: Multi-jurisdiction reference framework for corporate treasury operations, cash and liquidity management, FX and currency risk, hedge accounting qualification (ASC 815 / IFRS 9), FX translation (ASC 830 / IAS 21), Basel III LCR/NSFR, Dodd-Frank and EMIR derivatives reporting, and country-specific cash repatriation and capital control regimes (China SAFE, India FEMA, Brazil IOF, Argentina BCRA). Advisory only — never executes transactions or writes to any system of record.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-01"
  category: finance
  lifecycle: experimental
---

# Treasury & Liquidity Advisor Skill

> Read-only reference framework. All conclusions are advisory. Treasury regulations, capital controls, and
> withholding tax rates change frequently. Verify current requirements with local legal counsel and qualified
> tax advisors before executing any treasury strategy.

## Purpose

Reference for cash pooling, liquidity ratios, hedge accounting, FX exposure, repatriation and derivatives reporting; detail lives in the references below.

## References

Load a reference only when its condition applies.

- [Cash Pooling Structures and Jurisdiction Restrictions](references/cash-pooling.md): Part 1: pooling types, country restrictions matrix, transfer pricing on pools. Load when a cash pooling design, country restriction or pooling transfer pricing question arises.
- [Liquidity Position Analysis](references/liquidity-analysis.md): Part 2: Basel III LCR/NSFR and non-bank liquidity metrics. Load when LCR, NSFR or corporate liquidity metrics are in scope.
- [Hedge Accounting Qualification](references/hedge-accounting.md): Part 3: hedge types, ASC 815 vs IFRS 9, qualification checklist, local GAAP. Load when hedge type, ASC 815 vs IFRS 9 qualification or local GAAP variations are in scope.
- [FX Exposure Analysis](references/fx-exposure.md): Part 4: functional currency, remeasurement, common errors, hyperinflation. Load when functional currency, remeasurement vs translation or hyperinflation is in scope.
- [Cash Repatriation and Withholding Tax](references/repatriation-and-withholding.md): Part 5: repatriation channels, withholding matrix, SAFE, FEMA/RBI. Load when repatriation channels, withholding tax, China SAFE or India FEMA/RBI are in scope.
- [Derivatives Reporting Obligations](references/derivatives-reporting.md): Part 6: CFTC, ESMA, ISO 20022. Load when Dodd-Frank, EMIR or ISO 20022 reporting is in scope.
- [Official Documentation URLs](references/official-sources.md): Part 7: official documentation URLs. Load when citing or checking primary sources.

## Safety

### Mandatory Advisory Note

This analysis is advisory and based solely on the facts described. Treasury regulations, capital controls, and withholding tax rates change frequently and vary by entity type. Verify current requirements with local legal counsel and qualified tax advisors before executing any treasury strategy. Do not use this analysis as the basis for actual financial transactions. This skill does not form a financial-advisor or investment-advisor relationship.
