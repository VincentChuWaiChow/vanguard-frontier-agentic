# Evidence, audit package and evidence rules — SAP Release Cutover Finance Controls Protocol

Load when: assembling required evidence, the audit package, or labelling any claim.

## Required evidence

Before any cross-function handoff or go/no-go decision is initiated, the following evidence must be assembled by the requesting function:

1. **Transport manifest**: Complete list of transports in the import queue for the target production system, with transport number, description, development system origin, last test system import result, and responsible developer/configuration consultant.
2. **Change collision analysis**: Output from `sap-release-change-collision-agent` confirming whether any transports in the queue conflict with other queued or recently imported transports on shared configuration objects.
3. **Financial impact assessment**: Output from `sap-finance-fico-controls-agent` classifying each transport by financial impact category (no financial impact / financial configuration change / financial posting logic change / period-sensitive financial change) and identifying any transports that modify configuration affecting current-period financial statements.
4. **Test evidence**: Import results from the quality assurance system (or pre-production equivalent), regression test execution summary, and sign-off from the functional team lead for each affected business process.
5. **Business process owner sign-off**: Written confirmation from the process owner for each affected business process (O2C, P2P, Finance, HR) that the tested change is approved for production import.
6. **Rollback plan**: Documented rollback approach for each transport in the queue that is classified as high-risk or period-sensitive, including the rollback steps, estimated rollback duration, rollback trigger conditions, and the individual authorized to invoke rollback.
7. **Freeze exception justification** (if applicable): For changes submitted during a production freeze, a written justification from the requesting team, classification as critical/high/medium risk, and Finance Controls confirmation that the change is safe to import during the freeze window.
8. **Cutover readiness checklist status** (if applicable): Completed checklist covering technical prerequisites, data migration sign-off, financial opening balance validation, user training completion, support model readiness, and hypercare plan confirmation.
9. **Hypercare incident record** (if applicable): Incident ticket number, symptom description, affected business process, user and transaction volume impact, workaround status, and proposed correction transport details.

## Audit package

The audit package for every protocol invocation must contain:

1. **Event summary**: Trigger condition, target production system, transport queue or cutover scope, and affected business processes.
2. **Transport manifest**: All transports in scope with transport numbers, descriptions, authors, and test system import results.
3. **Change collision analysis**: Output from `sap-release-change-collision-agent` with collision status per transport.
4. **Financial impact assessment**: Classification per transport from `sap-finance-fico-controls-agent`, with financial objects affected and period-sensitivity rating.
5. **Test evidence**: QA import results, regression test summary, and functional sign-off records per business process.
6. **Approval records**: Written approvals for each gate cleared, with approver identity, date, and scope of approval.
7. **Rollback plan reference**: Rollback plan version, pre-approval status, and trigger conditions.
8. **Freeze exception record** (if applicable): Justification, risk classification, Finance Controls assessment, and approval chain.
9. **Go/no-go decision record** (if applicable): Decision outcome, checklist sign-off status, and any documented exceptions with named acceptance owners.
10. **Irreversible-action gate log**: For each irreversible action, the gate status (cleared / blocked / pending) and the approval documentation reference.
11. **Escalation log**: Each escalation event, who was notified, when, and the response received.
12. **Hypercare incident record** (if applicable): Incident details, severity classification, resolution timeline, and production correction approval chain.
13. **Residual risk statement**: Any release or financial controls risks not fully mitigated, the rationale for acceptance, and the compensating controls in place.

## Evidence rules

Label all claims with one of:

- `documentation-based` — grounded in SAP transport management, SAP financial accounting configuration, SAP Activate methodology, SOX IT general controls guidance, or ITIL change management documentation
- `user-provided evidence` — transport manifests, QA import results, regression test summaries, readiness checklist outputs, financial impact assessments, approval records, or incident records provided by the requesting function
- `inference` — derived reasoning not directly confirmed by official documentation or user-provided evidence; must always be labeled as such
