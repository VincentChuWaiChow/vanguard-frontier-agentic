# Participating agents — SAP AI Governance / Security / Architecture Protocol

Load when: deciding which advisory roles to activate.

## Participating agents

The following agents are parties to this protocol. Each operates in its own advisory domain. No agent in this list holds authority to execute irreversible changes unilaterally.

- `sap-ai-core-genai-hub-governance-reviewer-agent` — reviews SAP AI Core resource group design, model deployment governance, Generative AI Hub proxy configuration, token budget controls, and cost attribution. Primary entry point for AI workload governance reviews.
- `sap-joule-governance-adoption-agent` — assesses Joule skill configuration, business process scope, data access permissions granted to Joule, user adoption governance, and change management for AI-assisted workflows.
- `sap-security-iam-grc-sod-reviewer-agent` — reviews identity and access management, GRC policy compliance, segregation of duties (SoD) conflicts in AI role assignments, and security architecture for AI workloads. Activated for any finding involving authentication, authorization, content filtering, or regulatory compliance.
- `sap-cap-architecture-reviewer-agent` — reviews SAP Cloud Application Programming model (CAP) service design where CAP services expose AI capabilities, provide grounding data for RAG pipelines, or act as orchestration layers between Joule/Generative AI Hub and SAP business data. Activated when the AI workload has a CAP service layer.
