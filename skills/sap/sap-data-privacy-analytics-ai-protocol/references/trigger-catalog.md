# Full trigger list — SAP Data Privacy Analytics AI Protocol

Load when: the request may fit beyond the triggers above.

## Remaining triggers

- **Embedding generation from SAP data**: SAP data (ERP documents, HR records, financial statements, customer records) is being converted into vector embeddings for storage in a vector database used by an AI model.
- **Prompt logging and retention**: An AI system built on SAP Generative AI Hub, Joule, or a custom AI Core deployment logs user prompts or model responses in a way that may capture sensitive data from system context, few-shot examples, or user input.
- **Generative AI Hub usage review**: A team is deploying or expanding usage of SAP Generative AI Hub and the prompt designs, model configurations, or orchestration flows have not been reviewed for data privacy compliance or confidential data leakage risk.
- **Joule adoption governance**: Joule is being activated for a new business function (HR, Finance, Procurement, Sales) and the grounding data, user context injection, and output logging approach have not been assessed for PII handling, data minimization, and consent requirements.
- **Model outputs that could leak data**: A generative AI model produces outputs (generated text, structured responses, summaries, recommendations) that may contain or reconstruct sensitive data from training or retrieval context.
