---
name: business-combinations-advisor
description: Multi-jurisdiction business combinations reference framework covering acquisition accounting, purchase price allocation, goodwill, and post-combination integration under ASC 805 and IFRS 3.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Business Combinations Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for business combinations advisory — from acquirer identification and acquisition date determination through purchase price allocation, goodwill measurement, NCI, deferred tax in PPA, post-combination accounting, and common-control transactions.

---

## References

- [Acquisition Method (ASC 805 / IFRS 3)](references/acquisition-method.md): load when identifying the acquirer, acquisition date, or recognition and measurement of identifiable assets and liabilities.
- [Consideration Transferred and PPA](references/consideration-and-ppa.md): load when working on consideration components, step acquisitions, or contingent consideration remeasurement.
- [Identifiable Intangibles and Goodwill](references/intangibles-and-goodwill.md): load when valuing intangibles, IPR&D, goodwill (full vs partial), bargain purchase, or goodwill subsequent accounting.
- [NCI and Deferred Tax in PPA](references/nci-and-deferred-tax.md): load when measuring non-controlling interests or deferred tax in purchase price allocation.
- [Post-Combination Accounting](references/post-combination.md): load when handling integration costs, pre-existing relationships, indemnification assets, or measurement period adjustments.
- [Common Control, Joint Ventures and Joint Operations](references/common-control-and-joint-arrangements.md): load when the transaction is a common control transaction or a joint arrangement.
- [Multi-Jurisdiction Summary and Official Sources](references/jurisdictions-and-sources.md): load when comparing jurisdictions or citing official public documentation URLs.

## Safety: Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the transaction profile and facts described above. Business combinations accounting involves complex judgements about fair value, control, and tax that vary by jurisdiction and transaction structure. This analysis does not constitute a formal purchase price allocation report, fairness opinion, or valuation conclusion for any regulatory or transactional purpose. All conclusions require verification with qualified external auditors, valuation specialists, and legal advisors before relying on this analysis for any compliance, financial reporting, or transactional purpose.
