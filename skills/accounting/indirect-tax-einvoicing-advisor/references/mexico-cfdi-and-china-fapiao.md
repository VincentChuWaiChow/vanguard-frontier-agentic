# Mexico CFDI and China Fapiao

Load when: the question involves Mexico CFDI 4.0 or China Golden Tax and fapiao.

## Part 4: Mexico — CFDI 4.0

### CFDI 4.0 Overview

**Status**: Mandatory since 1 April 2023; supersedes CFDI 3.3.

| Element | Detail |
|---|---|
| Legal basis | Código Fiscal de la Federación (CFF) Art. 29, 29-A; SAT technical specifications |
| Full name | Comprobante Fiscal Digital por Internet versión 4.0 |
| Authorization | Real-time validation and stamping via PAC (Proveedor Autorizado de Certificación) authorized by SAT |
| UUID (folio fiscal) | 36-character unique identifier assigned by PAC at stamping; legal proof of issue |
| XML schema | Namespace cfdi: v4; Anexo 20 technical specification |
| Digital seal | CSD (Certificado de Sello Digital) — issuer's cryptographic signature; PAC adds its own stamp (timbre fiscal digital) |
| Mandatory new fields in v4.0 | Recipient's full legal name; recipient's RFC; recipient's postal code (domicilio fiscal); export indicator; periodicity for global CFDI |
| Archiving | 5 years (SAT may request XML files) |

### CFDI Complementos (Add-ons)

| Complemento | Purpose |
|---|---|
| Nómina (payroll) | Employee payroll payments; required for wage expense deductibility |
| Comercio Exterior | Cross-border goods exports; required for ISR/IVA deduction on exports |
| Carta Porte | Freight and transport; mandatory for road, rail, air, maritime transport within Mexico since 2022 |
| Pagos (payment receipt) | Records actual payment when invoice issued with deferred payment; reconciles accounts receivable |
| Leyendas Fiscales | Tax-required legends for specific industries |

### CFDI Cancellation — Motivos

| Motivo | Reason |
|---|---|
| 01 | Invoice issued with errors with a replacement invoice |
| 02 | Invoice issued with errors without a replacement invoice |
| 03 | Operation was not carried out |
| 04 | Nominative (relates to global or simplified invoice) |

- Recipient has 72 hours to accept or reject a cancellation request (for motivos 01/02/03)
- Automatic acceptance if no response within 72h
- Cancellation request transmitted via PAC to SAT cancellation service

### Global CFDI (POS)

- For B2C sales where individual CFDI is not required (small transactions)
- Issued with RFC XAXX010101000 (domestic) or XEXX010101000 (foreign)
- Issued daily, weekly, biweekly, or monthly depending on taxpayer regime
- Must include all B2C sales for the period not covered by individual CFDIs

---

## Part 5: China — Golden Tax System and Fapiao

### Fapiao System

The fapiao (发票) is China's official invoice and the primary mechanism for VAT input credit and corporate income tax deduction.

| Type | Purpose | VAT Credit |
|---|---|---|
| VAT Special Invoice (增值税专用发票) | B2B supplies; used to claim VAT input credit | Yes — buyer claims input credit |
| VAT Ordinary Invoice (增值税普通发票) | B2C or exempt supplies; documentation only | No input credit |
| Electronic Ordinary Invoice (电子普通发票) | Digital version of ordinary invoice | No input credit |
| Digital e-Fapiao (数电票) | New fully digital format replacing all above | Both special and ordinary versions |

### Golden Tax Phase IV — Digital E-Fapiao (数电票)

- **Status**: Piloted from 2021 (selected regions); national rollout ongoing 2023–2025; replacing paper and legacy electronic fapiao
- **Model**: Taxpayer issues digital fapiao through Golden Tax IV system (税务数字账户); no physical invoice; buyer receives digital copy
- **Format**: XML-based digital record assigned unique electronic invoice number (电子发票号码) by tax authority
- **Input VAT credit**: VAT special e-fapiao eligible for input credit; ordinary e-fapiao not eligible
- **Verification**: Buyer verifies via National VAT Invoice Inspection Platform (全国增值税发票查验平台)

### VAT Rates

| Rate | Applicable Sectors |
|---|---|
| 13% | Standard rate: goods, real estate, construction |
| 9% | Agricultural products, utilities, transportation, basic necessities |
| 6% | Services: financial services, modern services, consumer services, postal, telecoms |
| 0% | Exports (zero-rated with refund mechanism) |
| Exempt | Small-scale taxpayers below threshold; specified exempt services |

### Small-Scale Taxpayer Threshold

- Annual VAT-taxable turnover ≤ RMB 5 million → small-scale taxpayer; VAT collected at 3% (reduced to 1% during COVID relief periods)
- Above RMB 5 million → general taxpayer; eligible for VAT input credit; must use Golden Tax system for fapiao issuance

---
