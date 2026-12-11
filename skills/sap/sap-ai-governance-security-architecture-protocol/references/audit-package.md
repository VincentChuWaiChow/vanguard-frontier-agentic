# Audit package — SAP AI Governance / Security / Architecture Protocol

Load when: closing a session or assembling the handoff package.

## Audit package

At session close, this protocol produces an audit package containing:

1. **Workload summary** — AI products in scope, business use case, data classification, and compliance frameworks.
2. **Evidence inventory** — list of evidence artifacts received (types only; no raw content), with redaction confirmation.
3. **Per-role findings** — advisory output from each activated agent role, labelled by evidence level, risk tier, and governance domain.
4. **Threat model summary** — key identified threats (prompt injection, data leakage, model access, output auditability) with likelihood and impact assessment.
5. **Compliance gap summary** — gaps against declared regulatory frameworks (EU AI Act, GDPR, SOX, internal AI policy).
6. **Decision rights mapping** — pending decisions and named approvers for each recommended action.
7. **Irreversible-action gate status** — whether any irreversible action has been recommended, and whether human approval has been confirmed.
8. **Escalation log** — which escalation owners were notified and what action was requested.
9. **Handoff status** — whether the package is ready to submit to a guarded-mutating operator gate.

The audit package must be retained for the duration of the AI workload's production lifecycle and for the post-decommission retention period required by applicable regulatory frameworks.
