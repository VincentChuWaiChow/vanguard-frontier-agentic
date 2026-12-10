# UK Making Tax Digital and Australia GST

Load when: the question involves UK MTD, Australia GST or Peppol.

## Part 6: UK — Making Tax Digital

### MTD VAT

**Status**: Mandatory since April 2019 for all VAT-registered businesses (below £85K threshold since April 2022).

| Requirement | Detail |
|---|---|
| Legal basis | Finance Act 2016 §§122–131; VAT Notice 700/22 |
| Scope | All VAT-registered businesses filing UK VAT returns |
| Digital records | VAT records must be kept digitally (accounting software or spreadsheet with MTD-compatible bridging) |
| Digital links | End-to-end digital links required from source records through to VAT return submission; no manual re-keying |
| Submission | Via MTD-compatible software using HMRC API; direct submission to HMRC VAT API |
| Frequency | Quarterly (standard); monthly optional; annual accounting scheme available |

### VAT Return Boxes 1–9

| Box | Content |
|---|---|
| Box 1 | VAT due on sales and other outputs |
| Box 2 | VAT due on acquisitions from EU (post-Brexit: imports under postponed VAT accounting) |
| Box 3 | Total VAT due (Box 1 + Box 2) |
| Box 4 | VAT reclaimed on purchases and other inputs |
| Box 5 | Net VAT to pay to HMRC or reclaim (Box 3 minus Box 4) |
| Box 6 | Total value of sales and outputs (ex. VAT) |
| Box 7 | Total value of purchases and inputs (ex. VAT) |
| Box 8 | Total value of goods supplied to EU countries (post-Brexit: applicable to NI protocol only) |
| Box 9 | Total value of goods acquired from EU countries (post-Brexit: NI protocol) |

### MTD ITSA — Income Tax Self Assessment

**Status**: Effective 6 April 2026 (phased; originally 2023, delayed twice).

| Phase | Date | Scope |
|---|---|---|
| Phase 1 | 6 April 2026 | Self-employed and landlords with annual income > £50,000 |
| Phase 2 | 6 April 2027 | Self-employed and landlords with annual income > £30,000 |
| Phase 3 | TBD | Lower income threshold; general partnerships |

- **Quarterly updates**: 4 quarterly updates per tax year submitted digitally to HMRC via MTD-compatible software; not a full return — income and expenditure summary
- **End of Period Statement (EOPS)**: Annual statement confirming quarterly data; submitted after tax year end
- **Final Declaration**: Replaces Self Assessment tax return; confirms all income sources; filed by 31 January following tax year end

Source: HMRC MTD ITSA guidance — https://www.gov.uk/guidance/using-making-tax-digital-for-income-tax

---

## Part 7: Australia — GST and Peppol E-Invoicing

### GST Framework

| Element | Detail |
|---|---|
| Legal basis | A New Tax System (Goods and Services Tax) Act 1999 (GST Act) |
| Standard rate | 10% on taxable supplies |
| Taxable supply (s9-5) | Supply for consideration; in course of enterprise; connected with Australia; supplier registered or required to be registered |
| GST-free supplies (Div 38) | Basic food, medical services, childcare, education, exports |
| Input taxed supplies (Div 40) | Financial supplies, residential rent, precious metals |
| Registration threshold | Annual turnover ≥ AUD 75,000 (or AUD 150,000 for non-profit) |
| BAS (Business Activity Statement) | Periodic return reporting GST collected and GST credits (input tax credits) |
| Filing frequency | Monthly (turnover > AUD 20M), quarterly (standard), or annual |

### Peppol E-Invoicing

**Status**: Voluntary adoption; government committed to mandate review.

| Element | Detail |
|---|---|
| Standard | A-NZ Peppol BIS Billing 3.0 (based on European Peppol BIS Billing 3.0 with A-NZ extensions) |
| Network | Peppol 4-corner model: supplier → supplier's Access Point → recipient's Access Point → recipient |
| Government adoption | All Australian government agencies required to be Peppol-capable to receive e-invoices (from 1 July 2022) |
| B2B adoption | Voluntary; businesses encouraged but not yet mandated to adopt |
| ATO guidance | ATO supports Peppol as the national e-invoicing standard — https://www.ato.gov.au/business/gst/ |
| Mandatory mandate | Under ongoing review; no confirmed mandatory B2B date as of 2026 |

---
