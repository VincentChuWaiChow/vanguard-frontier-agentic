# Participating agents — SAP Data Privacy Analytics AI Protocol

Load when: deciding which advisory roles to activate.

## Participating agents

The following agents operate within this protocol. Each holds a defined role and must not act outside its lane without explicit cross-function approval per the decision rights table.

- `sap-datasphere-data-product-architect-agent` — Specialist for Datasphere space governance, data product design, data access control layer (DAC), data sensitivity classification within Datasphere, and approved data flow paths. Does not modify live Datasphere spaces or data products.
- `sap-analytics-cloud-planning-governance-agent` — Specialist for SAP Analytics Cloud model governance, story-level data access controls, export policy compliance, and business intelligence data classification. Does not modify live SAC models or export configurations.
- `sap-ai-core-genai-hub-governance-reviewer-agent` — Specialist for SAP AI Core deployment governance, Generative AI Hub model and orchestration review, prompt design compliance, logging configuration assessment, and AI model output risk review. Does not modify live AI Core deployments or Generative AI Hub configurations.
- `sap-joule-governance-adoption-agent` — Specialist for Joule skill activation governance, grounding data scope review, user context injection assessment, PII handling in Joule interactions, and adoption readiness for business functions. Does not modify live Joule configurations.
