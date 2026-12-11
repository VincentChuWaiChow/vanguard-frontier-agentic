# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow
1. Open the financial period close workspace in Dynamics 365 Finance; load the applicable close template for the period type (month-end, quarter-end, year-end).
2. Execute subledger close tasks in sequence: Accounts Payable, Accounts Receivable, Fixed Assets, Inventory, and Project Operations.
3. Perform bank reconciliation for all bank accounts in scope; escalate any unexplained reconciling items above the materiality threshold.
4. Run currency revaluation for all foreign-currency accounts; validate source FX rates against an approved reference.
5. Perform ledger-to-subledger reconciliation; confirm zero unexplained differences. Any difference halts the process.
6. Subledger close gate: d365-finance-close-to-report-agent confirms all subledger modules are closed and reconciled.
7. Post period-end accruals, adjustments, and eliminations as required; document all manual journal entries with supporting evidence.
8. For multi-entity environments: run consolidation, intercompany eliminations, and minority interest calculations.
9. Prepare draft financial statements: balance sheet, income statement, and cash flow statement.
10. Reconciliation sign-off gate: finance owner reviews and approves the reconciliation package.
11. Invoke fabric-power-bi-business-insights-governance-agent to refresh certified financial data in Microsoft Fabric; lock the reporting period to prevent further edits.
12. Report certification gate: finance owner certifies financial statements before reports are distributed.
13. Distribute certified financial reports via Power BI; record distribution event with timestamp and recipient list.
