# Comparison Table, Compliance Gaps and Official Sources

Load when: you need the jurisdiction comparison, common compliance gaps or official documentation URLs.

## Part 8: Jurisdiction Comparison Table

| Jurisdiction | Mandate Status | Format/Standard | Model | Cancellation |
|---|---|---|---|---|
| **Italy (SDI)** | Live (Jan 2019) — B2B & B2C | FatturaPA XML | Clearance (pre-delivery via SDI) | Credit note (nota di credito); no direct cancellation |
| **France** | Phased: receive Sep 2026; issue Sep 2026/Sep 2027 | Factur-X, UBL 2.1, CII | Y-model (PDP → PPF) | Amendment via corrective invoice |
| **Germany** | Receive: Jan 2025; Issue: Jan 2027/Jan 2028 | XRechnung (UBL/CII), ZUGFeRD | Post-audit (no central hub) | Correction invoice (Stornorechnung) |
| **Poland (KSeF)** | Mandatory Feb 2026 | FA_VAT XML | Clearance (KSeF platform) | Corrective invoice only; no deletion |
| **Romania (RO e-Factura)** | Mandatory Jan 2024 (all taxpayers) | UBL 2.1 XML | Clearance (ANAF within 5 days) | Storno via corrective invoice |
| **Spain (VERI*FACTU)** | Large: Jul 2025; All: Jan 2026 | XML with hash chain | Post-audit with real-time reporting to AEAT | Cancellation event transmitted to AEAT |
| **Brazil (NF-e)** | Live (mandatory since ~2010) | NF-e XML layout 4.0 | Clearance (real-time SEFAZ) | Cancel within 24h (168h with permission); correction via CC-e |
| **India (IRP)** | Mandatory (threshold ₹5 crore) | JSON → IRP validates; PDF output | Clearance (IRP → IRN+QR) | Cancel within 24h of IRN; after that, credit/debit note |
| **Mexico (CFDI 4.0)** | Live (mandatory Apr 2023) | XML + PAC stamp (UUID) | Clearance (real-time via PAC) | Motivos 01–04; recipient 72h accept/reject |
| **China (Golden Tax IV)** | Rolling out 2023–2025 nationally | Digital e-fapiao XML | Government-issued (tax authority assigns) | No cancellation; red-letter fapiao (冲红) for corrections |
| **UK (MTD VAT)** | Mandatory (all VAT-registered) | API submission via MTD software | Post-audit (HMRC digital records + API) | Amendment via adjusted VAT return |
| **Australia (Peppol)** | Voluntary (government: mandatory receive) | Peppol BIS Billing 3.0 | 4-corner network (post-audit) | Business-level credit note |

---

## Part 9: Common Compliance Gaps and Risk Flags

| Gap | Jurisdiction | Article/Rule Violated | Detection |
|---|---|---|---|
| Missing mandatory invoice fields (e.g., VAT number, sequential number) | EU all | Art. 226 EU VAT Directive 2006/112/EC | Invoice completeness audit against Art. 226 checklist |
| Incorrect place of supply for B2B services | EU | Art. 44 EU VAT Directive | Review service contracts for establishment facts |
| OSS threshold exceeded without registration | EU | Art. 59c EU VAT Directive | Monthly B2C cross-border sales monitoring |
| NF-e XML rejected by SEFAZ, paper note used without authorization | Brazil | Ajuste SINIEF 07/2005 | SEFAZ rejection log review |
| CC-e used to correct value or emitter identity | Brazil | CONFAZ CC-e rules | CC-e field validation |
| Missing IRN in B2B invoice above threshold | India | CGST Rules 2017 Rule 48(4) | Invoice register IRN coverage check |
| IRP cancellation attempted after 24h window | India | CGST e-Invoice FAQ — GSTN | IRN timestamp vs. cancellation request timestamp |
| CFDI issued without valid PAC stamp (UUID missing) | Mexico | CFF Art. 29, 29-A | UUID presence check in XML |
| CFDI carta porte absent for goods transport | Mexico | SAT carta porte regulation (2022) | Transport document review |
| VAT special fapiao issued by non-general taxpayer | China | MOF VAT regulations | Taxpayer classification check |
| Digital link broken — manual re-keying into VAT return | UK | Finance Act 2016 §122; VAT Notice 700/22 | End-to-end data flow audit |
| MTD ITSA quarterly update missed | UK | Finance Act 2021 MTD ITSA provisions | Quarterly calendar compliance check |
| BAS not filed on time | Australia | GST Act s31-10 | ATO lodgment due date tracking |

---

## Part 10: Official Documentation — Publicly Accessible URLs

| Jurisdiction/Standard | Resource | URL |
|---|---|---|
| EU VAT Directive 2006/112/EC | EUR-Lex | https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32006L0112 |
| Italy SDI / FatturaPA | Agenzia delle Entrate (English) | https://www.agenziaentrate.gov.it/portale/web/english/nse/businesses/vat-in-italy |
| India GST e-Invoice IRP | GSTN / NIC IRP | https://einvoice1.gst.gov.in/ |
| Mexico CFDI 4.0 | SAT | https://www.sat.gob.mx/consultas/98850/comprobantes-fiscales-digitales-por-internet |
| UK MTD VAT | HMRC | https://www.gov.uk/government/collections/making-tax-digital-for-vat |
| UK MTD ITSA | HMRC | https://www.gov.uk/guidance/using-making-tax-digital-for-income-tax |
| Australia GST / Peppol | ATO | https://www.ato.gov.au/business/gst/ |

---
