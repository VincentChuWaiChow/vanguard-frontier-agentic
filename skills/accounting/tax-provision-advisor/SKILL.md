---
name: tax-provision-advisor
description: Multi-jurisdiction corporate income tax provision reference framework covering ASC 740 (US GAAP) and IAS 12 (IFRS). Covers current vs. deferred tax, temporary and permanent differences, deferred tax asset/liability recognition and measurement, valuation allowance (more-likely-than-not), uncertain tax positions (FIN 48 / ASC 740-10 two-step vs. IFRIC 23), OECD Pillar Two GloBE (IAS 12.4A mandatory temporary exception vs. ASC 740 no equivalent exception), enacted vs. substantively enacted tax rates, effective tax rate reconciliation, APB 23 / ASC 740-30 indefinite reinvestment assertion, intraperiod tax allocation, interim provision (estimated annual ETR method), and local GAAP variations (HGB, JGAAP/ASBJ, CAS 18, Ind AS 12). Advisory only — all outputs require verification by qualified tax counsel and external auditors.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-01"
  category: finance
  lifecycle: experimental
---

# Tax Provision Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for corporate income tax provision advisory — from the recognition and measurement of current and deferred taxes through valuation allowances, uncertain tax positions, Pillar Two interactions, and ETR reconciliation.

---

## References

Load only the reference that matches the question; detail lives there, not here.

- [Framework, Deferred Taxes and Valuation Allowance](references/framework-deferred-taxes-valuation-allowance.md) — Load when the question involves ASC 740 vs IAS 12 differences, deferred taxes or valuation allowance.
- [Uncertain Tax Positions and Pillar Two](references/uncertain-positions-and-pillar-two.md) — Load when the question involves uncertain tax positions, IFRIC 23 or Pillar Two.
- [Enacted Rates, ETR Reconciliation and Intraperiod Allocation](references/rates-etr-and-allocation.md) — Load when the question involves enacted rates, ETR reconciliation, interim provision or intraperiod allocation.
- [Local GAAP Variations and Official Sources](references/local-gaap-and-sources.md) — Load when the question involves HGB, JGAAP, CAS 18 or Ind AS 12, or you need official URLs.

## Safety — Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. Tax provision requirements vary by jurisdiction, entity type, and filing status and are subject to legislative change. This analysis does not constitute authoritative accounting guidance, a tax opinion, or legal advice in any jurisdiction. Verify all tax provision positions, uncertain tax positions, and Pillar Two exposures with qualified tax counsel and external auditors before relying on this analysis for financial reporting purposes.
