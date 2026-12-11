---
name: close-cycle-advisor
description: Multi-jurisdiction financial close cycle reference framework covering month-end, quarter-end, and year-end close. Provides regulatory filing deadlines by jurisdiction (SEC, EU TD, UK DTR, TSE/FSA, CSRC, SEBI, ASX, HKEX), record-to-report process steps, reconciliation standards, intercompany elimination requirements (ASC 810/IFRS 10), FX translation methodology (ASC 830/IAS 21), deferred tax computation (ASC 740/IAS 12), and GAAP variant comparison tables across US GAAP, IFRS, UK FRS 102, German HGB, JGAAP, CAS, and Ind AS. Advisory only — all outputs require external auditor verification for local statutory purposes.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-01"
  category: finance
  lifecycle: experimental
---

# Close Cycle Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for financial close cycle advisory — from regulatory filing deadlines through R2R process steps, reconciliation standards, GAAP variant comparisons, and common cutoff error patterns.

---

## References

- [Regulatory Filing Deadlines by Jurisdiction](references/filing-deadlines.md): load when tracking statutory filing deadlines for a jurisdiction.
- [Record-to-Report (R2R) Process Framework](references/r2r-process.md): load when designing or reviewing the close process and checklist.
- [Major GAAP Variants Affecting Close](references/gaap-variants.md): load when a GAAP variant changes close requirements.
- [Intercompany Elimination and FX Translation at Close](references/intercompany-and-fx-at-close.md): load when eliminating intercompany balances or checking FX translation errors at close.
- [Common Close Errors and Official Sources](references/close-errors-and-sources.md): load when diagnosing common close errors or citing official documentation URLs.

## Safety: Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. Local statutory reporting requirements vary by jurisdiction and entity type and change frequently. This analysis does not constitute authoritative accounting guidance, a compliance opinion, or a legal opinion in any jurisdiction. Verify statutory close requirements and filing deadlines with qualified local auditors and legal counsel before relying on this analysis for compliance purposes.
