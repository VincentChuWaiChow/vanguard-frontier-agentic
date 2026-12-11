# Part 6 — FP&A Technology, xP&A, and Platform Selection

Load when: selecting or governing FP&A and xP&A platforms.

## Part 6 — FP&A Technology, xP&A, and Platform Selection

### 6.1 Enterprise Planning Platform Landscape

| Platform | Vendor | Architecture | Primary Strength | Typical User Profile |
|---|---|---|---|---|
| **Anaplan** | Anaplan Inc. | Cloud-native; Hyperblock in-memory calculation engine | Complex multi-dimensional connected planning; xP&A integration; large enterprise | Fortune 500; complex supply chain / workforce / financial integration |
| **Adaptive Insights / Workday Adaptive Planning** | Workday | Cloud SaaS; sheet-based model structure | Ease of use; Workday HCM integration; mid-market to enterprise | Mid-market; Workday HCM customers |
| **OneStream XF** | OneStream Software | Cloud; unified platform (consolidation + planning) | Combined CPM/EPM: closes the gap between consolidation and planning; single platform | Enterprises seeking to replace Hyperion suite |
| **Vena Solutions** | Vena | Excel-based front-end; cloud database back-end | Excel familiarity; rapid time-to-value; mid-market | Mid-market; Excel-heavy FP&A teams |
| **IBM Planning Analytics (TM1)** | IBM | On-premise or cloud; TM1 cube-based calculation engine | Complex allocations; custom logic; existing IBM ecosystem | Enterprises with complex allocation logic; IBM shops |
| **Oracle EPM Cloud (EPBCS)** | Oracle | Cloud; Planning and Budgeting Cloud Service | Oracle ERP integration; existing Oracle EBS/Fusion customers | Oracle ERP customers; large enterprise |
| **SAP Analytics Cloud (SAC)** | SAP | Cloud; integrated with SAP ERP/S/4HANA | SAP ERP native integration; real-time actuals | SAP ERP customers |

### 6.2 Platform Selection Evaluation Criteria

**Functional criteria:**
- [ ] Driver-based modeling capability (formula flexibility vs. locked templates)
- [ ] Scenario management (number of versions; scenario comparison views)
- [ ] Rolling forecast support (horizon extension without rebuild)
- [ ] Workflow and approval routing (budget submission, review, approval chains)
- [ ] Reporting and visualization (self-service; board-quality output)
- [ ] Writeback to ERP / GL (actuals pull; no-writeback to source required for advisory posture)

**Technical criteria:**
- [ ] Calculation performance at model scale (number of dimensions, data points, users)
- [ ] ERP / source system integration (pre-built connectors vs. custom ETL)
- [ ] Data governance (version control, audit trail, access controls)
- [ ] Cloud architecture (SaaS vs. on-premise; disaster recovery)
- [ ] API availability for xP&A integration

**Total cost of ownership (TCO) factors:**
- License cost (per user / per module / platform fee)
- Implementation cost (internal FTE + system integrator)
- Ongoing administration and model maintenance
- Training and change management
- ERP integration maintenance

### 6.3 xP&A — Extended Planning and Analysis

xP&A (extended planning and analysis), coined by Gartner (2020), extends financial planning to integrate operational plans across the enterprise into a unified, connected planning platform.

**xP&A integration dimensions:**

| Operational Domain | Integration with Financial Plan | Key Driver Link |
|---|---|---|
| **Workforce planning (HR)** | Headcount plan → SG&A, R&D, COGS (labor) | FTE additions/terminations × loaded cost per FTE |
| **Sales planning (CRM)** | Pipeline → revenue forecast; quota → commissions | Win rate × pipeline by stage; ARR bookings |
| **Supply chain / operations** | Production plan → COGS, inventory, CapEx | Units produced × standard cost; capacity CapEx |
| **Marketing** | Campaign spend → demand generation → revenue | CAC, LTV, conversion rates by channel |
| **Capital planning** | CapEx plan → PP&E, depreciation, cash flows | Project milestone payments; depreciation schedule |

**xP&A governance requirements:**
- Single definition of each shared driver (e.g., headcount: one authoritative source, not FP&A and HR maintaining separate counts).
- Clear data lineage from operational system of record to planning platform.
- Change management: operational business partners must understand how their inputs affect the financial model.

### 6.4 FP&A Technology Data Governance

- **Version control:** Lock budget and forecast versions at board approval; maintain read-only archive.
- **Access control:** Role-based access; input access only to data owners; read-only for downstream consumers.
- **Audit trail:** Log all model changes (who, when, what) — required for SOX-controlled entities (public companies subject to Sarbanes-Oxley Act, 15 U.S.C. § 7201 et seq.).
- **Data validation rules:** Prevent logically impossible inputs (e.g., negative headcount, revenue without corresponding COGS for unit-based models).
- **Actuals integration:** Pull actuals from ERP/GL on a defined schedule; avoid manual re-entry. Automated actuals feeds reduce reconciliation risk.
