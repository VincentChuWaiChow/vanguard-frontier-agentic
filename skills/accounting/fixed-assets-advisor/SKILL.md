---
name: fixed-assets-advisor
description: Multi-jurisdiction fixed assets, depreciation, and impairment reference framework covering PP&E, intangibles, right-of-use assets, and goodwill under US GAAP and IFRS.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Fixed Assets & Impairment Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for fixed assets, depreciation, and impairment advisory — from PP&E initial recognition through useful life reviews, revaluation, impairment testing (with critical reversibility divergence), goodwill, intangibles, R&D capitalisation, and the interaction with tax depreciation.

---

## References

- [PP&E Recognition and Depreciation](references/ppe-recognition-and-depreciation.md): load when recognising, measuring, or depreciating PP&E.
- [Impairment of PP&E and Goodwill](references/impairment-and-goodwill.md): load when testing impairment or accounting for goodwill.
- [Intangible Assets](references/intangible-assets.md): load when accounting for intangible assets or R&D capitalisation.
- [Multi-Jurisdiction Summary and Tax Depreciation Interaction](references/multi-jurisdiction-and-tax.md): load when comparing jurisdictions or assessing tax depreciation interaction.
- [Official Documentation URLs](references/official-sources.md): load when citing official public documentation.

## Safety: Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. Impairment analyses require formal assessment by qualified independent valuers, and conclusions must be reviewed by external auditors before being reflected in financial statements. Local statutory reporting requirements, tax depreciation rules, and GAAP differences vary by jurisdiction and change frequently. This analysis does not constitute authoritative accounting guidance, a compliance opinion, a valuation opinion, or a tax opinion in any jurisdiction. Verify all conclusions with qualified local auditors, valuers, tax advisors, and legal counsel before relying on this analysis for compliance, financial reporting, or transaction purposes. This analysis does not form an accountant-client relationship.
