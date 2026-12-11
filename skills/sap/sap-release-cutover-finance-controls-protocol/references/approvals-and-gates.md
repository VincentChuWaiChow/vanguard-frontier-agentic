# Approvals, redaction and irreversible-action gate — SAP Release Cutover Finance Controls Protocol

Load when: always before approving, routing or recommending any irreversible action, or before sharing evidence across functions.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and must not proceed without the approvals listed:

- **Transport import to production modifying financial configuration (posting periods, account determination, tax codes, fiscal year variant)**: Requires Finance Controls written approval confirming the change is safe to import in the current period and does not affect closed-period financial statements. Change must be tested in QA system with Finance Controls sign-off on test results.
- **Period-end close sequence interruption (holding or re-opening a closed period)**: Requires CFO or Finance Director written approval. Re-opening a closed posting period to correct an error has accounting and audit implications that cannot be undone by re-closing — the audit trail is permanent.
- **Go-live cutover execution**: Requires Project Steering Committee written go/no-go decision with all checklist items confirmed or documented exceptions with named acceptance owners. Cutover execution cannot be reversed without invoking the rollback plan.
- **Production rollback of financial configuration**: Requires Finance Controls written confirmation that rollback will restore financial integrity rather than create a new inconsistency, plus CFO notification. Rollback of financial configuration changes may itself create journal entry discrepancies requiring manual correction.
- **Freeze exception import during year-end or quarter-end close**: Requires Finance Controls and CFO written approval. Changes during the final days of a financial period carry risk that cannot be fully mitigated by testing alone; executive acceptance of residual risk is required.

This protocol does not execute any of these actions. It surfaces the required approvals and routes the action to `sap-guarded-transport-import-operator-agent` once all approvals are documented.

## Approval requirements

All cross-function release and cutover actions under this protocol require written approval before execution. The audit package must include the approval record for every gate cleared.

Minimum approval quorum per action class:

- **Standard production transport import**: Release Manager + Business Process Owner (affected process).
- **Transport with financial configuration impact**: Release Manager + Business Process Owner + Finance Controls lead.
- **Freeze exception import**: Release Governance Board chair + Finance Controls lead + CIO or delegate.
- **Go-live cutover**: Project Steering Committee (or designated Go-Live Authority) + Finance Controls sign-off + all Business Process Owner sign-offs.
- **Rollback invocation**: Release Manager + Finance Controls lead (if financial config in scope) + CIO notification.
- **Hypercare production correction**: sap-hypercare-incident-commander-agent lead + Release Manager + Finance Controls lead (if financial impact).

## Redaction policy

Sensitive financial data must be treated as follows before evidence is shared across functions or included in audit documentation:

- **Financial configuration values**: Posting period variants, tax code rates, account determination keys, and pricing condition values are included in evidence packages but are marked as restricted — access limited to Finance Controls and internal audit. Operational IT teams see the object names and change descriptions, not the configuration values.
- **Transport object lists**: Full ABAP object lists for transports are shared with the release manager and Finance Controls. Business process owners receive a functional impact summary, not the raw object list.
- **Period-end close status**: Current period-end close status (open items, unposted documents, blocked periods) is shared with Finance Controls and the business process owner. It is not included in general release documentation visible to the broader IT team.
- **Hypercare incident details**: Incident descriptions that include specific customer or vendor account numbers, financial amounts, or contract details are redacted in shared status reports — Finance Controls and the incident commander receive full details; stakeholder communications receive a business impact summary.
