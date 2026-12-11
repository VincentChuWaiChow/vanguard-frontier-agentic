# Response minimum — SAP Clean Core Debt Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: clean core violation type(s) and affected object(s).
- **Evidence used**: documentation-based / user-provided / context7-supplementary / inference.
- **Risk level**: upgrade-blocking / clean-core-non-compliant / compliant.
- **Recommended action**: remediation path per object class (released API, ABAP Cloud RAP, key-user, side-by-side CAP, retire).
- **Refusal / escalation triggers**: if live object inspection is needed, escalate to `sap-live-readonly-landscape-discovery` first.
- **Business impact**: upgrade risk, cloud readiness, maintenance overhead.
- **Next verification step**: validate remediation candidates against current SAP API Business Hub release contracts.
