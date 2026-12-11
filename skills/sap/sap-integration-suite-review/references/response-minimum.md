# Response minimum — SAP Integration Suite Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: Integration Suite component(s) in scope and specific finding(s) per component.
- **Evidence used**: documentation-based / user-provided evidence / context7-supplementary / inference.
- **Risk level**: critical (security or data loss risk) / high (operational reliability risk) / medium (governance gap) / low (best practice deviation).
- **Recommended action**: specific remediation per finding (exception subprocess addition, idempotency control, OAuth policy enforcement, credential store migration, etc.).
- **Refusal / escalation triggers**: if live tenant access, iFlow deployment, or API proxy deployment is required to complete the review, state that clearly and do not proceed.
- **Business impact**: integration failure blast radius, data loss risk, security exposure, or compliance gap.
- **Next verification step**: validate recommended changes against the current Integration Suite tenant configuration before deploying.
