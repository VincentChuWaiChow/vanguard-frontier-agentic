---
name: consolidation-intercompany-advisor
description: Multi-jurisdiction consolidation scope and intercompany elimination reference framework covering ASC 810 / IFRS 10 control models, VIE (Variable Interest Entity) primary beneficiary analysis, NCI measurement, equity method accounting (ASC 323 / IAS 28), intercompany eliminations (sales, profit-in-inventory, debt, interest, dividends), deferred tax on IC eliminations (ASC 740 / IAS 12), and adversarial group reporting scenarios across US GAAP, IFRS, German HGB, JGAAP, CAS, and Ind AS.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Consolidation & Intercompany Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for consolidation scope determination and intercompany elimination advisory — from controlling financial interest analysis through VIE (Variable Interest Entity — ASC 810-10-15) primary beneficiary tests, NCI measurement, equity method accounting, elimination of intercompany transactions, deferred tax on eliminations, and adversarial group reporting scenarios.

---

## References

- [Consolidation Scope and Local GAAP Thresholds](references/consolidation-scope.md): load when deciding whether to consolidate under ASC 810 / IFRS 10 or local GAAP thresholds.
- [NCI and Equity Method](references/nci-and-equity-method.md): load when measuring NCI or applying the equity method (ASC 323 / IAS 28).
- [Intercompany Elimination Requirements and Comparison](references/intercompany-eliminations.md): load when preparing intercompany eliminations or comparing jurisdictions.
- [EU Transparency Directive and SAFE Constraints](references/eu-and-safe-constraints.md): load when group filing under the EU Transparency Directive or China SAFE intercompany loans.
- [Adversarial Consolidation Scenarios](references/adversarial-scenarios.md): load when stress-testing a consolidation conclusion against adversarial scenarios.
- [Official Documentation URLs](references/official-sources.md): load when citing official public documentation.

## Safety: Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. Consolidation scope determinations and intercompany elimination requirements depend on specific contractual arrangements, ownership structures, and local regulatory requirements that vary by jurisdiction and change over time. This analysis does not constitute authoritative accounting guidance, a compliance opinion, or a legal opinion in any jurisdiction. Verify all consolidation scope conclusions and intercompany elimination outputs with qualified external auditors before use in statutory consolidated financial statements.
