---
name: equity-compensation-advisor
description: Multi-jurisdiction equity-based compensation reference framework covering stock options, RSUs, ESPPs, and performance awards under ASC 718 and IFRS 2.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Equity Compensation Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for equity-based compensation advisory — from award classification and fair value measurement through vesting and expense recognition, modification accounting, tax effects, and country-specific rules.

---

## References

- [Award Classification and Stock Option Fair Value](references/award-classification-and-options.md): load when classifying an award or measuring stock option fair value.
- [RSUs, PSUs, and ESPPs](references/rsus-psus-espps.md): load when the award is an RSU, PSU, or ESPP.
- [Forfeitures and Modification Accounting](references/forfeitures-and-modifications.md): load when handling forfeitures or award modifications.
- [Tax Effects and Official Sources](references/tax-effects-and-sources.md): load when analysing tax windfall/shortfall effects or citing official documentation URLs.

## Safety: Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the award profile and facts described above. Equity compensation accounting involves complex interactions between accounting standards, tax law, and securities regulations that vary by jurisdiction and change frequently. This analysis does not constitute legal, tax, or securities advice. Verify all conclusions with qualified external auditors, tax advisors, and legal counsel before relying on this analysis for any compliance or transactional purpose.
