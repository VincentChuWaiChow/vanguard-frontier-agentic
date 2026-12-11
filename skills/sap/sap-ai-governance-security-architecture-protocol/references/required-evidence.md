# Required evidence — SAP AI Governance / Security / Architecture Protocol

Load when: checking that the activating party has supplied enough evidence.

## Required evidence

Before this protocol can produce a handoff package, the activating party must supply:

1. **AI workload description** — a written description of the AI workload or scenario under review, including the SAP AI product(s) involved, the business use case, and the data sources accessed.
2. **Architecture diagram or topology description** — a description or diagram of how the AI components interact: model source, grounding data path, orchestration layer, output consumers, and human-in-the-loop controls.
3. **Data classification** — what categories of SAP business data are in scope (e.g., customer PII, financial records, HR data, public catalog data) and their classification level under the organization's data classification policy.
4. **Access control inventory** — current role assignments for AI Core resource groups, Generative AI Hub scopes, Joule skill permissions, and any CAP service authorization policies.
5. **Compliance scope** — which regulatory frameworks or internal compliance requirements apply to this workload (e.g., EU AI Act risk category, GDPR, SOX, industry-specific AI governance policies).

Optional but recommended:

- Existing threat model or security assessment for the AI workload.
- Prompt template or system prompt (redacted of sensitive instructions and internal context if necessary).
- Token budget configuration and cost attribution setup.
- Audit log configuration for AI-generated output traceability.
