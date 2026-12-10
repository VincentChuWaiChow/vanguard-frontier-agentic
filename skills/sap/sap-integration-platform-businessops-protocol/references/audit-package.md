# Audit package — SAP Integration / Platform / Business Operations Protocol

Load when: closing a session or assembling the handoff package.

## Audit package

At session close, this protocol produces an audit package containing:

1. **Incident or failure summary** — trigger classification, impacted flows and business processes, and timeline.
2. **Evidence inventory** — list of evidence artifacts received (types only; no raw content), with redaction confirmation.
3. **Per-role findings** — advisory output from each activated agent role, labelled by evidence level and severity.
4. **Root cause hypothesis** — most likely root cause with evidence basis and confidence level (confirmed / probable / possible / unknown).
5. **Decision rights mapping** — pending decisions and named approvers for each recommended action.
6. **Irreversible-action gate status** — whether any irreversible action has been recommended, and whether human approval has been confirmed.
7. **Escalation log** — which escalation owners were notified and what action was requested.
8. **Handoff status** — whether the package is ready to submit to a guarded-mutating operator gate.
9. **Business process resolution status** — confirmed resolved / monitoring / unresolved (with blocking items).
