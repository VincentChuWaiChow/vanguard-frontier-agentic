# Response minimum — SAP Datasphere Data Product Architecture Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: design domain(s) affected (space design / data flows / semantic models / data products / data access controls / SAC integration / HANA Cloud integration) and specific finding(s).
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (data isolation breach or access control failure) / high (data architecture failure or pipeline reliability risk) / medium (governance gap or modeling quality gap) / low (best practice deviation).
- **Recommended action**: specific remediation per finding (space restructure, DAC rule addition, output port configuration, semantic usage annotation, model redesign, or connection type change).
- **Refusal / escalation triggers**: if live Datasphere tenant access, space file inspection, or data flow execution log access is required to complete the review, state that clearly and do not proceed.
- **Business impact**: data isolation risk, analytics quality risk, pipeline reliability risk, cost overrun, or compliance gap.
- **Next verification step**: validate recommended changes against the current Datasphere tenant configuration before applying.
