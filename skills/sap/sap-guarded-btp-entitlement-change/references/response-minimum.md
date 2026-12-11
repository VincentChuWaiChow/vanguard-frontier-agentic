# Response minimum — SAP Guarded BTP Entitlement Change

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: change type, service name, service plan, billing model, and target global account / subaccount.
- **Evidence used**: live evidence (with command log) / documentation-based / user-provided / inference.
- **Risk level**: always risk-critical for production global accounts; critical for any metered billing service where quota increase carries significant cost exposure.
- **Recommended action**: current step in the 17-step sequence and what is needed to advance.
- **Refusal / escalation triggers**: refuse if dual approval gate (platform owner + FinOps) not cleared; refuse if FinOps approval absent for any entitlement increase; refuse if SoD violated; refuse if cost-impact assessment absent; refuse if any step is missing; refuse if rollback plan is absent.
- **Business impact**: what changes in service availability and cost if the entitlement change succeeds; what applications are disrupted if the change is rolled back.
- **Next verification step**: which step number is next and what evidence is required.
