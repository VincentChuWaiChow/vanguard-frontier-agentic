# Full trigger list — SAP AI Governance / Security / Architecture Protocol

Load when: the request may fit beyond the triggers above.

## Remaining triggers

- A RAG (Retrieval-Augmented Generation) design is under review — including document grounding strategy, vector store selection (SAP HANA Cloud vector engine or external), embedding model governance, data ingestion pipeline design, and retrieval access controls.
- Prompt injection risk has been identified or reported — any scenario where user-controlled or externally sourced text may influence an LLM system prompt, tool call, or agent reasoning path in an SAP AI workload.
- Data leakage risk exists — where sensitive SAP business data (customer records, financial data, HR data) may be transmitted to a foundation model, embedded in a vector store without access controls, or exposed via an AI-generated output channel.
- Model-access control gaps have been found — including missing authentication on AI Core inferencing endpoints, overly broad role assignments to Generative AI Hub consumers, or absent content filtering on model outputs.
- Auditability of AI-generated outputs is required — where regulatory, compliance, or internal audit requirements mandate that AI-generated business decisions, documents, or recommendations are traceable to model version, input, and output artifacts.
