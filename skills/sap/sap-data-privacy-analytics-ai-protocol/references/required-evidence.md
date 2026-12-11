# Required evidence — SAP Data Privacy Analytics AI Protocol

Load when: checking that the activating party has supplied enough evidence.

## Required evidence

Before any cross-function handoff is initiated, the following evidence must be assembled by the requesting function:

1. **Data source inventory**: List of all SAP data sources involved (Datasphere spaces and data products, SAP Analytics Cloud models and stories, ERP datasets, HR datasets), with system identifiers, data classification level, and data owner.
2. **Data flow diagram**: Documented path from source data through any transformation, export, embedding generation, RAG indexing, or AI prompt construction step to the final output or consumer.
3. **PII and sensitivity assessment**: Identification of all personal data elements (direct and indirect PII) and sensitive business data elements present in each data source in scope. Assessment performed against the organization's data classification policy.
4. **Consent and purpose documentation**: Legal basis for processing personal data in analytics or AI workloads (consent records, legitimate interest assessment, or contractual basis), and confirmation that the stated AI or analytics purpose is within the scope of the original collection purpose.
5. **Logging and retention configuration**: Description of what is logged by the AI system (prompts, responses, retrieved context, user identifiers), where logs are stored, retention period, and access controls on log storage.
6. **Model and orchestration configuration**: For AI Core or Generative AI Hub deployments, the model ID(s) in use, orchestration flow, grounding data scope, system prompt content (with any sensitive business context highlighted), and whether model output is cached or stored.
7. **Export and sharing controls**: For analytics exports, the destination (external system, third party, public dataset), the access control applied to the export, and whether re-identification risk has been assessed.
