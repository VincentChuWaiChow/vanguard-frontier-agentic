# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- d365-finance-close-to-report-agent — owns all period-close tasks in Dynamics 365 Finance: subledger posting, reconciliation, revaluation, consolidation, and financial statement preparation
- fabric-power-bi-business-insights-governance-agent — owns report certification, data refresh governance, and distribution of certified financial reports via Microsoft Fabric and Power BI

## Inputs required
- Period end date and fiscal period identifier
- Legal entity or consolidation group scope
- Close checklist template reference from Dynamics 365 Finance period close workspace
- Materiality threshold for reconciliation discrepancy escalation
- Report distribution list and certification sign-off owner

## Evidence required
- Subledger close confirmation for: Accounts Receivable, Accounts Payable, Fixed Assets, Inventory, and Project Operations (as applicable)
- Bank reconciliation sign-off
- Currency revaluation run confirmation with FX rates source
- Ledger-to-subledger reconciliation report showing zero unexplained differences
- Consolidation and elimination journal posting confirmation (multi-entity scenarios)
- Finance owner sign-off on financial statements before report publication
