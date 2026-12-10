# Response minimum — SAP S/4HANA Transformation Architecture Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: transformation strategy type (brownfield / greenfield / SDT / hybrid), deployment model, and SAP Activate phase alignment.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: transformation-blocking / high-risk / medium-risk / low-risk per dimension assessed.
- **Recommended action**: strategy recommendation or gap remediation path with rationale grounded in official SAP guidance.
- **Refusal / escalation triggers**: if live system data is required before assessment, redirect to `sap-live-readonly-landscape-discovery`; if custom code impact is the primary concern, redirect to `sap-custom-code-remediation-review`.
- **Business impact**: timeline risk, license model impact, extensibility restrictions, and organizational change management implications.
- **Next verification step**: which SAP Activate deliverable or Readiness Check finding to validate next before the transformation proceeds.
