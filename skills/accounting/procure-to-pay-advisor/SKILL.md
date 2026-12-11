---
name: procure-to-pay-advisor
description: Multi-jurisdiction procure-to-pay accounting reference covering PO matching, AP accruals, vendor management, and related compliance.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Procure-to-Pay Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for procure-to-pay (P2P) accounting advisory — from purchase order matching through AP accruals, vendor management, VAT/GST input credit recovery, and procurement fraud controls.

---

## References

Load only the reference that matches the question; detail lives there, not here.

- [PO Matching and AP Accruals](references/po-matching-and-ap-accruals.md) — Load when the question involves 2/3/4-way matching, variances, GRNI or AP cutoff.
- [Accounts Payable and Vendor Management](references/accounts-payable-and-vendor-management.md) — Load when the question involves invoice validation, discounts, supply chain financing or vendor master controls.
- [Accruals, Prepaids and VAT/GST on Purchases](references/accruals-prepaids-and-input-tax.md) — Load when the question involves prepaids, accrued liabilities, commitments or input tax recovery.
- [Procurement Fraud Controls, Comparison and Official Sources](references/fraud-controls-comparison-and-sources.md) — Load when the question involves SoD, due diligence, FCPA/UK Bribery Act, the comparison table or official URLs.

## Safety — Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. Local statutory, tax, and regulatory requirements vary by jurisdiction and change frequently. This analysis does not constitute authoritative accounting guidance, a compliance opinion, a tax opinion, or a legal opinion in any jurisdiction. Supply chain financing reclassification conclusions under IFRS IC 2020 and ASC 470 require entity-specific assessment with external auditors. Procurement fraud and anti-bribery conclusions require assessment by qualified legal counsel familiar with applicable law. Verify all conclusions with qualified local auditors, tax advisors, and legal counsel before relying on this analysis for compliance purposes. This analysis does not form an accountant-client relationship.
