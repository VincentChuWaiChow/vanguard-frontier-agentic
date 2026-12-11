---
name: capital-allocation-advisor
description: Multi-jurisdiction reference framework for corporate capital allocation, investment appraisal (NPV, IRR, MIRR, payback, profitability index), cost of capital (WACC, CAPM, hurdle rates), M&A valuation methods (DCF, trading comparables, precedent transactions, accretion/dilution), capital return policy (dividends vs. buybacks vs. reinvestment with ROIC > WACC test), and sensitivity/scenario analysis. Jurisdictional and tax overlays for US, EU, UK, Japan, China, India, and Australia. Advisory only — not investment advice and not a fairness opinion.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-01"
  category: finance
  lifecycle: experimental
---

# Capital Allocation Advisor Skill

> Read-only reference framework. All conclusions are advisory. Tax rates, regulatory requirements, and market
> benchmarks change frequently. Verify current requirements with qualified financial advisors, tax counsel,
> and legal advisors before making any capital allocation or investment decision.

## Purpose

Advisory reference for corporate capital allocation: investment appraisal, cost of capital, M&A valuation, capital return policy, scenario analysis and jurisdictional tax overlays.
Detail is split by topic into the reference files below; load only the part the question needs.

## References

- [Part 1 — Investment Appraisal Methods](references/investment-appraisal.md) — Load when appraising a project (NPV, IRR, MIRR, payback, PI).
- [Part 2 — Cost of Capital and WACC](references/cost-of-capital-wacc.md) — Load when computing WACC, CAPM, cost of debt or hurdle rates.
- [Part 3 — M&A Valuation Methods](references/ma-valuation.md) — Load when valuing an M&A target or modelling accretion/dilution.
- [Part 4 — Capital Return Policy](references/capital-return-policy.md) — Load when choosing between reinvestment, dividends and buybacks.
- [Part 5 — Sensitivity and Scenario Analysis](references/sensitivity-scenario.md) — Load when running sensitivity, scenario, Monte Carlo or real-option analysis.
- [Part 6 — Jurisdictional and Tax Overlays](references/jurisdiction-tax-overlays.md) — Load when applying tax rates, withholding tax or thin-capitalization rules by jurisdiction.
- [Part 7 — Official Documentation URLs](references/official-documentation-urls.md) — Load when citing an official source for a capital allocation claim.

## Safety — Mandatory Advisory Note

- Read-only reference framework: no live systems, no execution, no mutation.
- Every conclusion is advisory; verify with qualified professionals before acting.

This analysis is advisory and based solely on the facts described. It does not constitute investment advice, a fairness opinion, a formal valuation conclusion, or a securities recommendation of any kind. Tax rates, regulatory requirements, market benchmarks, and corporate tax rules change frequently and vary by entity type, jurisdiction, and individual circumstances. Verify current requirements with qualified financial advisors, tax counsel, and legal advisors before making any capital allocation or investment decision. This skill does not form a financial-adviser or investment-adviser relationship.
