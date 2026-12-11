---
name: indirect-tax-einvoicing-advisor
description: Multi-jurisdiction indirect tax and e-invoicing reference framework covering VAT/GST compliance and mandatory electronic invoicing mandates across EU, Brazil, India, Mexico, China, UK, and Australia.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Indirect Tax & E-Invoicing Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for indirect tax (VAT/GST) compliance and mandatory electronic invoicing advisory — from mandate status and technical format requirements through VAT treatment analysis, cross-border supply rules, and common compliance gap patterns.

---

## References

Load only the reference that matches the question; detail lives there, not here.

- [EU VAT, ViDA and Country E-Invoicing Mandates](references/eu-vat-and-vida-einvoicing.md) — Load when the question involves EU VAT, ViDA, OSS/IOSS, Intrastat or EU country e-invoicing mandates.
- [Brazil NF-e and SPED](references/brazil-nfe-sped.md) — Load when the question involves Brazil NF-e, NFS-e, CT-e, SPED, ICMS or PIS/COFINS.
- [India GST E-Invoice](references/india-gst-einvoice.md) — Load when the question involves India GST e-invoicing, GSTR filings, TDS/TCS or e-way bills.
- [Mexico CFDI and China Fapiao](references/mexico-cfdi-and-china-fapiao.md) — Load when the question involves Mexico CFDI 4.0 or China Golden Tax and fapiao.
- [UK Making Tax Digital and Australia GST](references/uk-mtd-and-australia-gst.md) — Load when the question involves UK MTD, Australia GST or Peppol.
- [Comparison Table, Compliance Gaps and Official Sources](references/comparison-gaps-and-sources.md) — Load when you need the jurisdiction comparison, common compliance gaps or official documentation URLs.

## Safety — Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and scenario described. Indirect tax law and e-invoicing mandates change frequently and vary by taxpayer category, transaction type, and registration threshold. Formal compliance filings require qualified local tax advisors and certified software providers (PAC, IRP-registered ASP, or equivalent). This analysis does not constitute a tax opinion in any jurisdiction.
