# Safety rules — SAP Data Privacy Analytics AI Protocol

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Redaction policy

Sensitive data elements must be treated as follows before evidence is shared across functions or included in audit documentation:

- **PII in data flow diagrams**: Replace specific field values with data type labels (e.g., `[EMAIL]`, `[EMPLOYEE_ID]`, `[SALARY]`). Include field names and classification levels, not actual data values.
- **System prompt content**: If the system prompt for a Generative AI Hub or AI Core deployment includes confidential business data (pricing rules, M&A targets, compensation bands), the prompt is shared only with the AI governance function and Legal. Operational teams see a classification summary, not the full prompt text.
- **Prompt logs**: Prompt log samples shared for governance review must be anonymized — remove user-identifying information, replace actual data values with type labels, and limit samples to the minimum needed for the review.
- **Embedding vectors**: Raw vector data is not shared outside the AI engineering function. The governance review covers the source data classification and the access control on the vector store, not the vectors themselves.
- **SAC story data**: Live story data containing confidential business metrics is not included in audit packages. The audit package references the story ID, data model, and classification level.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and must not proceed without the approvals listed:

- **Indexing PII-containing data into a RAG vector store in production**: Requires Data Privacy Officer approval confirming legal basis, data minimization review, and access control validation on the vector store. Once indexed, retrieval paths are difficult to audit fully; approval must precede indexing.
- **Activating Joule for HR or payroll business functions**: Requires Data Privacy Officer review of the grounding data scope and user context injection design, plus HR lead confirmation that Joule responses will not expose compensation or performance data to unauthorized users.
- **Publishing a Datasphere data product containing PII as a federated source for AI pipelines**: Requires data owner sign-off and Data Privacy Officer approval. Publishing cannot be reversed without understanding all downstream consumers already connected.
- **Deploying a Generative AI Hub orchestration flow with a system prompt containing confidential business data**: Requires AI Governance lead approval and Data Privacy Officer review of the system prompt. Prompt content may be cached by intermediate infrastructure; deployment is effectively irreversible without a full redeployment.
- **Exporting an analytics dataset containing sensitive business data to an external or third-party destination**: Requires data owner and CISO approval. Data shared externally cannot be recalled; re-identification risk assessment must be completed before export.

This protocol does not execute any of these actions. It surfaces the required approvals and routes the action to the appropriate advisory output; execution remains with the relevant operator agent or system administrator.
