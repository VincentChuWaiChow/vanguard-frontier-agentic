# Evidence, audit package and evidence rules — SAP Procurement / License / FinOps / Vendor Protocol

Load when: assembling required evidence, the audit package, or labelling any claim.

## Required evidence

Before this protocol can produce a handoff package, the activating party must supply:

1. **Consumption snapshot** — BTP cockpit usage report, CPEA/BTPEA credit statement, or equivalent export showing actual vs. allocated consumption for the relevant period.
2. **Entitlement inventory** — current entitlement assignments at global account, directory, and subaccount level, including service plan names and quota values.
3. **Contract reference** — relevant SAP contract ID, RISE agreement reference, or Ariba contract document (redacted of commercially sensitive terms if necessary) identifying the obligation in scope.
4. **Trigger description** — a written description of the event that triggered this protocol (spike alert, audit notice, renewal deadline, SLA breach report, etc.).
5. **Business owner confirmation** — identification of the named business owner or cost center responsible for the entitlements or subscriptions under review.

Optional but recommended:

- SAP license measurement report or user count extract for license compliance reviews.
- Vendor contract schedule or SLA annexe for RISE/SLA events.
- Ariba contract compliance report for procurement-side leakage reviews.

## Audit package

At session close, this protocol produces an audit package containing:

1. **Trigger summary** — what event activated the protocol and when.
2. **Evidence inventory** — list of evidence artifacts received (types only; no raw content), with redaction confirmation.
3. **Findings per participating role** — advisory output from each relevant agent role, labelled by evidence level.
4. **Decision rights mapping** — which decisions are pending and who holds approval authority.
5. **Irreversible-action gate status** — whether any irreversible action has been recommended, and whether human approval has been confirmed.
6. **Escalation log** — which escalation owners were notified and what action was requested.
7. **Handoff status** — whether the package is ready to submit to a guarded-mutating operator gate.

The audit package must be retained by the activating team for a minimum of 12 months or for the duration of the relevant contract, whichever is longer.

## Evidence rules

Label all claims with one of:

- `documentation-based` — grounded in SAP Help Portal, SAP RISE documentation, SAP Ariba product documentation, or official SAP FinOps guidance.
- `user-provided evidence` — consumption exports, entitlement summaries, contract references, or measurement reports supplied by the user.
- `inference` — derived reasoning not directly confirmed by official documentation or user evidence; always label as inference and note the assumption.
