# Response minimum — SAP Integration / Platform / Business Operations Protocol

Load when: composing the final response.

## Response minimum

Every protocol session must return, at minimum:

- **Trigger classification** — which "When to use" condition(s) activated the protocol.
- **Participating roles activated** — which of the four agents' advisory domains are relevant to this session.
- **Evidence received** — inventory of what was supplied, with confirmation of redaction compliance.
- **Root cause hypothesis** — most likely root cause with confidence level and evidence basis.
- **Findings per domain** — advisory output for each activated role, with evidence labels and severity.
- **Decision rights table** — who must approve each pending remediation action.
- **Irreversible-action gate status** — whether irreversible actions are in scope and whether human approval has been confirmed.
- **Business process impact** — current status of the affected business process (outage active / degraded / recovering / resolved).
- **Audit package readiness** — whether the session is complete enough to produce a handoff package for the operator gate.
- **Next step** — the specific human action required to proceed (e.g., "Obtain Integration Platform Lead approval for iFlow redeployment and submit handoff package to the integration flow operator gate").
