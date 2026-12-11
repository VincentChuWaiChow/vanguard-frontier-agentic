# Response minimum — SAP AI Governance / Security / Architecture Protocol

Load when: composing the final response.

## Response minimum

Every protocol session must return, at minimum:

- **Trigger classification** — which "When to use" condition(s) activated the protocol.
- **Participating roles activated** — which of the four agents' advisory domains are relevant to this session.
- **Evidence received** — inventory of what was supplied, with confirmation of redaction compliance.
- **Threat model summary** — key threats identified (prompt injection / data leakage / model access / auditability) with confidence level.
- **Findings per domain** — advisory output for each activated role, with evidence labels and risk tier.
- **Compliance gap summary** — gaps against declared regulatory frameworks.
- **Decision rights table** — who must approve each pending action.
- **Irreversible-action gate status** — whether irreversible actions are in scope and whether human approval has been confirmed.
- **Audit package readiness** — whether the session is complete enough to produce a handoff package.
- **Next step** — the specific human action required to proceed (e.g., "Present this package to the AI Governance Board and CISO for production model deployment approval").
