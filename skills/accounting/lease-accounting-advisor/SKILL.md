---
name: lease-accounting-advisor
description: Multi-jurisdiction lease accounting reference framework covering ASC 842 (US GAAP) and IFRS 16, with additional coverage of UK FRS 102 (2024 periodic review amendments effective 1 Jan 2026), German HGB, JGAAP (ASBJ Statement No. 34, effective FY beginning on/after 1 Apr 2027), CAS No. 21 (China), and Ind AS 116 (India). Covers lease identification, lessee classification (ASC 842 dual model vs. IFRS 16 single finance model), right-of-use asset and lease liability measurement, discount rates (incremental borrowing rate vs. rate implicit in lease), lessor accounting (sales-type / direct-financing / operating), short-term and low-value exemptions, lease modifications and remeasurement, and sale-leaseback transactions. Advisory only — all outputs require external auditor verification for local statutory purposes.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-01"
  category: finance
  lifecycle: experimental
---

# Lease Accounting Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for lease accounting advisory — from lease identification through lessee and lessor classification, measurement, modification, and cross-GAAP comparison tables.

---

## References

Load only the reference that matches the question; detail lives there, not here.

- [Lease Identification and Lessee Classification](references/identification-and-lessee-classification.md) — Load when you are identifying a lease or classifying it as a lessee.
- [Measurement, Discount Rate and Modifications](references/measurement-discount-rate-modifications.md) — Load when you are measuring a lease, determining the IBR, or handling modifications and remeasurement.
- [Lessor, Sale-Leaseback and Exemptions](references/lessor-sale-leaseback-exemptions.md) — Load when the question involves lessor accounting, sale-leaseback, or short-term and low-value exemptions.
- [Effective Dates, GAAP Comparison and Official Sources](references/effective-dates-comparison-and-sources.md) — Load when you need effective dates, the GAAP comparison table or official documentation URLs.

## Safety — Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. Lease accounting conclusions depend heavily on contract-specific facts, jurisdiction, and entity type. Standards in several jurisdictions (UK FRS 102, JGAAP) are subject to forthcoming amendments — verify effective dates and transition rules. This analysis does not constitute authoritative accounting guidance, a compliance opinion, or a legal opinion in any jurisdiction. Verify lease accounting treatments with qualified local auditors and legal counsel before relying on this analysis for compliance purposes. No accountant-client relationship is formed.
