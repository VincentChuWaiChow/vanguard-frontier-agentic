# Safety rules — SAP AI Governance / Security / Architecture Protocol

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Redaction policy

All evidence submitted to this protocol must be redacted before processing:

- Remove all OAuth tokens, API keys, service keys, and AI Core resource group credentials.
- Remove all personally identifiable information (PII) from example prompts, RAG grounding documents, and model output samples.
- Remove all proprietary system prompt content, internal business logic, and trade-secret instructions from prompt templates beyond what is necessary to assess the governance risk.
- Remove all customer names, personal identification numbers, and financial account data from example payloads.
- Label redacted fields with `[REDACTED]`.

This protocol does not store, persist, or transmit evidence artifacts or prompt content. Evidence is used only within the advisory session in which it is provided.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and require explicit human approval before any recommendation is executed:

- Deploying a custom model to a production AI Core resource group (cannot be instantly rolled back without re-deploying the previous version).
- Granting a Joule skill access to a new category of SAP business data (immediately expands AI's data access scope; rollback requires skill reconfiguration and redeployment).
- Enabling a new foundation model in the Generative AI Hub for production consumer access (immediately available to all authorized consumers).
- Removing content filtering from an AI Core inferencing endpoint (immediately eliminates output safety controls for all consumers of that endpoint).
- Deleting or overwriting a vector store index used for RAG grounding (immediate data loss; requires full reingestion to restore).
- Revoking an AI Core resource group credential used by a production AI application (immediately breaks all applications using that credential).

This protocol does not invoke any guarded-mutating operator gate. It produces a signed handoff package. A human must present that package to the appropriate operator gate and confirm approval before any mutation proceeds.
