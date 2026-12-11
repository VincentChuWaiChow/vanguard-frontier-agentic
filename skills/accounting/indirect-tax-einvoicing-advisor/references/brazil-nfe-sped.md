# Brazil NF-e and SPED

Load when: the question involves Brazil NF-e, NFS-e, CT-e, SPED, ICMS or PIS/COFINS.

## Part 2: Brazil — NF-e and SPED Ecosystem

### NF-e — Nota Fiscal Eletrônica

**Status**: Mandatory for most goods transactions since 2010; real-time clearance model.

| Element | Detail |
|---|---|
| Legal basis | Ajuste SINIEF 07/2005; CONFAZ protocol |
| XML layout | NF-e layout 4.0 (NFe_v4.00.xsd) |
| Authorization | Real-time SEFAZ (Secretaria da Fazenda) of issuing state via SOAP web service |
| Access key (chave de acesso) | 44-digit key; includes CNPJ, model, series, number, ICMS code, issuer type, emission date, random code |
| DANFE | Documento Auxiliar da NF-e — printed representation (A4 or DANFE Simplificado); not the legal document |
| CC-e (Carta de Correção Eletrônica) | Correction letter for minor errors; maximum 3 per NF-e; cannot correct: value, tax base, CFOP, emitter/recipient identity |
| Cancellation | Within 24 hours of authorization (or up to 168 hours with state SEFAZ permission); cancellation event transmitted to SEFAZ |
| Archiving | 5 years (XML files); issuer and recipient both must archive |

### NFS-e — Nota Fiscal de Serviços Eletrônica

- **Scope**: Services (ISS — Imposto Sobre Serviços); regulated at municipal level
- **ISS legal basis**: LC 116/2003 (Lei Complementar 116/2003) — national framework; municipalities set rates 2%–5%
- **NFS-e National Standard**: Federal government launched national NFS-e standard (Nota Fiscal de Serviços Eletrônica Nacional) in 2022; municipalities progressively adopting
- **Model**: Municipal clearance — NFS-e issued and authorized by municipal system; each municipality has own portal

### CT-e and MDF-e

| Document | Purpose |
|---|---|
| CT-e (Conhecimento de Transporte Eletrônico) | Electronic transport document for cargo transport by road, rail, air, water, or pipeline; mandatory for freight |
| MDF-e (Manifesto Eletrônico de Documentos Fiscais) | Groups NF-e and CT-e documents for a single transport route; required for interstate transport |

### SPED — Sistema Público de Escrituração Digital

| Module | Content |
|---|---|
| ECD (Escrituração Contábil Digital) | Digital bookkeeping — trial balance, chart of accounts, general ledger |
| ECF (Escrituração Contábil Fiscal) | Corporate income tax (IRPJ/CSLL) return; derives from ECD |
| EFD-ICMS/IPI | State VAT (ICMS) and federal excise (IPI) fiscal books; filed monthly per state |
| EFD-Contribuições | PIS/COFINS contributions fiscal books; filed monthly |

### ICMS — State VAT

- **Rates**: Interstate rates 4% (industrialized imports), 7% (South/Southeast to North/Northeast/Center-West states), 12% (other routes); internal state rates 17%–20%
- **DIFAL (Diferencial de Alíquota)**: On interstate B2C sales after EC 87/2015; split between origin and destination state; rules revised after STF ruling in 2021/2022
- **Substituição Tributária (ST)**: ICMS collected upfront by the first party in supply chain; applies to specific goods listed in interstate agreements (protocolos/convênios CONFAZ)

### PIS/COFINS

| Regime | PIS Rate | COFINS Rate | Credits |
|---|---|---|---|
| **Cumulative** (Regime Cumulativo) | 0.65% | 3.00% | No input credits |
| **Non-Cumulative** (Regime Não Cumulativo) | 1.65% | 7.60% | Full input credits on qualifying inputs |

- Lucro Real companies: non-cumulative regime
- Lucro Presumido / Simples Nacional companies: cumulative regime
- Legal basis: Laws 10.637/2002 (PIS non-cumulative) and 10.833/2003 (COFINS non-cumulative)

---
