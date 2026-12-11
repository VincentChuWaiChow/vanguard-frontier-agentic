# Full trigger list — SAP Release Cutover Finance Controls Protocol

Load when: deciding whether a request fits this protocol beyond the headline triggers.

## Additional triggers

Invoke this protocol when any of the following trigger conditions apply:

- **Financial-period close impact**: A pending or recently completed transport modifies financial configuration (posting period variants, document types, account determination, tax codes, fiscal year variant, controlling area settings) or business logic affecting financial postings (pricing procedures, output determination, goods movement account assignment, revenue account mapping).
- **O2C or P2P business process disruption**: A transport, configuration change, or system migration has caused or risks causing disruption to order-to-cash (O2C) or procure-to-pay (P2P) processes during a period when business volume is high or process interruption has material revenue or liability impact.
- **Inventory valuation impact**: A transport or migration affects material ledger configuration, standard cost estimates, moving average price calculation, or valuation area assignment in a way that could alter inventory values on the balance sheet.
- **Revenue recognition impact**: A transport or configuration change modifies SAP Revenue Accounting and Reporting (RAR) setup, SD billing plan configuration, contract account assignment, or multi-element arrangement allocation in a way that could affect revenue recognized in the current or prior period.
- **Hypercare escalation**: The system is in a defined hypercare period post-go-live and an incident, defect, or configuration issue has been escalated that requires a production correction outside the standard change process.
