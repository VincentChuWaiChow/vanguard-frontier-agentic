# Response minimum — SAP Transformation Portfolio Triage Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: workstream domain(s) affected (S/4HANA conversion / BTP platform / integration / security / data migration / change management) and specific triage finding(s).
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (dependency or sequencing failure that threatens the program delivery date or regulatory commitment) / high (workstream without readiness gate or with unresolved blocking dependency) / medium (RAID gap or workstream prioritization imbalance) / low (best practice deviation in program structure).
- **Recommended action**: specific triage remediation per finding (resequence, add readiness gate, escalate unowned RAID item, restructure dependency, deprioritize low-value workstream).
- **Refusal / escalation triggers**: if live project tool access or SAP Cloud ALM data is required to complete the triage, state that clearly and do not proceed.
- **Business impact**: program delivery risk, regulatory deadline exposure, budget overrun risk, or scope creep from underplanned workstreams.
- **Next verification step**: validate workstream sequencing and dependency map against the program's current project plan before communicating to stakeholders.
