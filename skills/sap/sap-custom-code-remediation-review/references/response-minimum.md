# Response minimum — SAP Custom Code Remediation Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: ATC check variant used, finding severity distribution, and primary deprecated API or violation pattern identified.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: upgrade-blocking / clean-core-non-compliant / technically-functional-but-non-standard / compliant.
- **Recommended action**: remediation path per finding class (replacement API, ATC exemption with justification, key-user extensibility, ABAP Cloud RAP rewrite, or retire).
- **Refusal / escalation triggers**: if live object enumeration is required, redirect to `sap-live-readonly-landscape-discovery`; if replacement API release contract needs verification, direct to SAP API Business Hub.
- **Business impact**: conversion timeline risk, upgrade support cost, clean core compliance posture after remediation.
- **Next verification step**: which ATC findings or deprecated APIs to validate against current SAP API Business Hub release contracts and S/4HANA simplification item catalog before implementing the remediation plan.
