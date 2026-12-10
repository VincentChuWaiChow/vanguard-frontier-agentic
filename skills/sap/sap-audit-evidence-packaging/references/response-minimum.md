# Response minimum — SAP Audit Evidence Packaging

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: control domain(s) in scope (SoD / Access Management / Change Management / Financial Controls / System Configuration) and the specific controls or evidence gaps being addressed.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (control with no evidence; unmitigated gap before audit deadline) / high (partial evidence; evidence not covering full audit period) / medium (evidence present but chain-of-custody incomplete; redaction not applied) / low (minor metadata gap; reproducibility risk only).
- **Recommended action**: specific evidence artifact to collect, redaction to apply, chain-of-custody metadata to add, or framework mapping to document.
- **Refusal / escalation triggers**: if live SAP system access, GRC report extraction, or audit log query is required to complete the evidence package, state that clearly and direct to `sap-live-readonly-landscape-discovery` or `sap-live-readonly-identity-trust-discovery` for the evidence gathering step.
- **Business impact**: audit finding risk, regulatory non-compliance, certification failure, or evidence admissibility challenge.
- **Next verification step**: confirm chain-of-custody completeness and redaction with the control owner before submitting evidence to an external auditor.
