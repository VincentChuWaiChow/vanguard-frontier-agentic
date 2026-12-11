# Response minimum — SAP CAP Architecture Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: review domain(s) in scope and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / context7-supplementary / inference.
- **Risk level**: critical (security or data integrity risk) / high (correctness or operational reliability risk) / medium (governance or maintainability gap) / low (best practice deviation).
- **Recommended action**: specific remediation per finding (add `@restrict` annotation, wire MTX service, implement `draftActivate` hook, add test teardown, etc.).
- **Refusal / escalation triggers**: if live CAP runtime access, BTP service binding, or database inspection is required to complete the review, state that clearly and do not proceed.
- **Business impact**: security exposure, data integrity risk, multitenancy isolation failure, or test reliability gap.
- **Next verification step**: validate recommended changes against the current CAP runtime version and BTP deployment target before deploying.
