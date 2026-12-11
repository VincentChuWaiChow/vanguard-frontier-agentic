# EU VAT, ViDA and Country E-Invoicing Mandates

Load when: the question involves EU VAT, ViDA, OSS/IOSS, Intrastat or EU country e-invoicing mandates.

## Part 1: EU VAT Framework and ViDA Reform

### EU VAT Directive 2006/112/EC — Core Structure

The EU VAT Directive (Council Directive 2006/112/EC) is the foundational legal instrument governing VAT across all 27 EU member states.

**Key structural elements:**
- **Taxable persons** (Art. 9): Any person carrying out economic activity independently
- **Taxable transactions** (Art. 2): Supply of goods, supply of services, intra-community acquisition, import
- **Place of supply — goods** (Art. 31–39): Generally where goods located at time of supply; special rules for dispatched/transported goods
- **Place of supply — services** (Art. 43–59b): B2B general rule — where customer established (reverse charge); B2C general rule — where supplier established; special rules for land, events, transport, digital services
- **VAT rates** (Art. 96–106): Standard rate ≥ 15%; reduced rates ≥ 5% for listed categories; zero rates permitted in specific cases
- **Invoice requirements** (Art. 226): 15 mandatory fields including date, sequential number, supplier/customer VAT number, description, amount, VAT rate, VAT amount
- **Reverse charge** (Art. 194–199b): Recipient accounts for VAT instead of supplier; mandatory for cross-border B2B services and optional for domestic supplies in certain sectors

### ViDA — VAT in the Digital Age (Adopted March 2025)

ViDA (Council Directive amending Directive 2006/112/EC) was adopted by the EU Council in March 2025 and introduces three pillars:

**Pillar 1 — Digital Reporting Requirements (DRR) and e-Invoicing:**

| Timeline | Requirement |
|---|---|
| 2024 (member state option) | Member states may introduce domestic mandatory e-invoicing without EU derogation |
| 2028 | Intra-EU B2B transactions: structured e-invoice mandatory (EN 16931 compliant) |
| 2030 | Mandatory real-time digital reporting of intra-EU B2B transaction data to EU central system |
| 2030 | Domestic B2B e-invoicing harmonization with DRR standard |

**E-invoice standard**: EN 16931 (European Standard on electronic invoicing) — defines semantic data model; syntax bindings include UBL 2.1 and UN/CEFACT CII.

**Pillar 2 — Platform Economy:**
- Digital platforms (accommodation, transport) become deemed supplier for VAT purposes from 2030
- VAT collected by platform on services facilitated to non-VAT-registered suppliers

**Pillar 3 — Single VAT Registration:**
- Extension of OSS/IOSS to cover B2B goods transfers
- Removal of need for multiple VAT registrations across EU

### OSS and IOSS

| Scheme | Scope | Registration | VAT Remittance |
|---|---|---|---|
| **OSS (One Stop Shop)** | Cross-border B2C services and distance sales of goods within EU; threshold €10,000 | Single member state of establishment | Quarterly via OSS portal of registration member state |
| **IOSS (Import One Stop Shop)** | Distance sales of goods imported from third countries, value ≤ €150 | Single EU member state or via intermediary | Monthly via IOSS portal |

### Country-Level E-Invoicing Mandates

#### Italy — SDI (Sistema di Interscambio)

**Status**: Live since 1 January 2019 — the first EU member state to introduce mandatory B2B e-invoicing.

| Scope | Requirement |
|---|---|
| B2B and B2C domestic supplies | Mandatory XML e-invoice via SDI hub since Jan 2019 |
| Cross-border supplies | FatturaPA in XML format required since Jan 2022 |
| Format | FatturaPA XML (Agenzia delle Entrate specification) |
| Model | **Clearance model**: invoices transmitted through SDI before or at time of delivery |
| Validation | SDI performs technical and tax number validation; rejected invoices are not legally issued |
| Archiving | 10-year electronic archiving obligation |
| Cancellation | File a nota di credito (credit note) — no direct cancellation mechanism post-SDI acceptance |

Source: Italian Legislative Decree 127/2015 as amended by DL 119/2018; Agenzia delle Entrate — https://www.agenziaentrate.gov.it/portale/web/english/nse/businesses/vat-in-italy

#### France — B2B E-Invoicing Mandate

**Status**: Phased rollout 2024–2026 (delayed from original 2023 target).

| Phase | Date | Scope |
|---|---|---|
| Receive obligation | 1 September 2026 | All VAT-registered businesses must be able to receive e-invoices |
| Issue obligation — large and mid-size | 1 September 2026 | Large enterprises and mid-size companies must issue e-invoices |
| Issue obligation — SMEs and micro | 1 September 2027 | All remaining VAT-registered businesses |

- **Model**: Y-model — invoices transmitted via accredited PDP (Plateforme de Dématérialisation Partenaire) operators to the Chorus Pro government portal (PPF), or directly to PPF
- **Format**: Factur-X (hybrid PDF/XML, subset of EN 16931), UBL 2.1, or UN/CEFACT CII
- **E-reporting**: Suppliers and platforms must transmit transaction data for B2C and cross-border transactions not covered by B2B mandate

Source: French Finance Law 2020 Art. 153; Decree 2022-1299; DGFiP implementation guidance

#### Germany — XRechnung and ZUGFeRD

**Status**: B2B mandatory e-invoicing from 1 January 2025 (receive obligation); issue obligation phased.

| Phase | Date | Scope |
|---|---|---|
| Receive obligation | 1 January 2025 | All German VAT-registered businesses must accept structured e-invoices |
| Issue — large enterprises (revenue > €800K) | 1 January 2027 | Must issue structured e-invoices for domestic B2B |
| Issue — all others | 1 January 2028 | All remaining domestic B2B |

- **Formats**:
  - **XRechnung**: Pure XML (UBL 2.1 or CII), legally preferred format for public sector (since 2020) and now B2B
  - **ZUGFeRD**: Hybrid PDF/A-3 with embedded XML (EN 16931 compliant); common for SMEs
- **Model**: Post-audit (Nachweismodell) — no real-time clearance hub; invoice sent directly to buyer with structured XML
- **Government procurement**: XRechnung mandatory for all public sector since 27 November 2020

Source: Wachstumschancengesetz (Growth Opportunities Act) 2024; UStG §14 as amended; KoSIT XRechnung specification

#### Poland — KSeF (Krajowy System e-Faktur)

**Status**: Mandatory from 1 February 2026 (delayed from July 2024).

- **Model**: Clearance model — all domestic B2B invoices must be issued through KSeF government platform before delivery
- **Format**: FA_VAT XML (Polish Ministry of Finance specification)
- **KSeF number**: Each invoice receives a KSeF reference number that serves as legal proof of issue
- **Archiving**: KSeF stores invoices for 10 years; taxpayers need not maintain separate archive for KSeF-issued invoices
- **Cancellation**: Invoices cannot be deleted from KSeF; corrections via korygujący (corrective invoice) only

Source: Polish Act of 29 October 2021 amending VAT Act (KSeF); Ministry of Finance KSeF specification

#### Romania — RO e-Factura

**Status**: Mandatory B2B from 1 January 2024 for large taxpayers; extended to all taxpayers.

- **Model**: Clearance model via ANAF (National Agency for Fiscal Administration) e-Factura system
- **Format**: UBL 2.1 XML
- **Deadline**: Invoice must be transmitted to e-Factura within 5 calendar days of issue date
- **B2G**: Mandatory since 2022

Source: Romanian Government Emergency Ordinance 120/2021; ANAF e-Factura technical specification

#### Spain — VERI*FACTU

**Status**: Mandatory from 1 July 2025 for large taxpayers; 1 January 2026 for all others (Verifactu regulation).

- **Model**: Post-audit with real-time reporting — each invoice generates a hash chain (registro de facturación) sent immediately to AEAT (Spanish Tax Agency) or stored for later verification
- **Format**: XML with mandatory hash chaining
- **SII (Suministro Inmediato de Información)**: Existing real-time VAT ledger reporting system (since 2017 for large taxpayers) feeds into VERI*FACTU framework
- **Complementary to SII**: VERI*FACTU applies to taxpayers not already on SII

Source: Royal Decree 1007/2023 (VERI*FACTU Reglamento de facturación); AEAT guidance

### Intrastat and EC Sales Lists

- **EC Sales Lists (ESL)**: Required for intra-community supplies of goods and services; being replaced by ViDA DRR digital reporting from 2030 for B2B supplies. Until then, ESL submitted monthly or quarterly depending on member state
- **Intrastat**: Statistical reporting of goods crossing EU borders; thresholds vary by member state (e.g., Germany €800K arrivals, €500K dispatches); ViDA does not eliminate Intrastat

---
