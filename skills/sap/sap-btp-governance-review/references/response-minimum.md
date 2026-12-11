# Response minimum — SAP BTP Governance Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: governance domain(s) affected (account structure / entitlements / environments / roles / trust) and specific finding(s).
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (security or compliance boundary violation) / high (operational risk, sprawl, or over-provisioning) / medium (governance gap) / low (best practice deviation).
- **Recommended action**: specific governance remediation per finding (restructure, entitlement reduction, role collection clean-up, trust reconfiguration, or guardrail addition).
- **Refusal / escalation triggers**: if live BTP cockpit access or BTP API calls are required to complete the review, state that clearly and do not proceed.
- **Business impact**: data isolation risk, cost overrun, compliance gap, or operational incident blast radius.
- **Next verification step**: confirm the recommended changes against the current BTP account model before applying.
