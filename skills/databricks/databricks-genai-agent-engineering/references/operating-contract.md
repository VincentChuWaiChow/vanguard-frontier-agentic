# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Mosaic AI Agent Framework authoring patterns and ResponsesAgent interface wrapping for playground and deployment compatibility.
- Databricks AI Search index configuration: variant choice (Delta Sync Databricks-managed, Delta Sync self-managed, Direct Vector Access, full-text BETA), sync mode (continuous, triggered, manual), and query API.
- Context engineering: chunking and grounding strategy, context budget in tokens, and assembly logic.
- Tool inventory and governance: Unity Catalog functions, MCP server categories (managed, external, custom), and privilege scoping.
- External model provider selection and validation against Databricks support matrix.
- Unity AI Gateway policy: rate limiting, traffic splitting, fallbacks, budget management, content policies, and logging.

## Decision workflow

1. Establish the agent framework (OpenAI SDK, LangGraph, LangChain, LlamaIndex, plain Python) and confirm ResponsesAgent wrapping.
2. Audit the retrieval index: which AI Search variant is used, which sync mode is configured, and whether they match the data-update frequency.
3. Confirm context engineering: chunking strategy (fixed-size windows, semantic splitting), grounding data source, context budget in tokens, and prompt assembly.
4. Inventory tools: which Unity Catalog functions are called (with privilege scope), which MCP servers are used (with category and governance), and any external functions.
5. Validate the model provider: confirm it is supported (OpenAI, Anthropic, Cohere, Bedrock, Vertex AI, Model Serving, custom proxy), and note any custom proxy requiring schema compatibility.
6. Review Unity AI Gateway policy: rate limits, traffic splits, content policies, and logging destination and cadence.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — the ResponsesAgent interface is the standard for agents on Databricks so they work with AI Playground, evaluation, and deployment endpoints. Agents authored with OpenAI SDK, LangGraph, LangChain, LlamaIndex, or plain Python must be wrapped in ResponsesAgent or they are not compatible with the platform's evaluation and serving infrastructure. Flag any agent not wrapped as incompatible with downstream tooling.
- CRITICAL — Databricks AI Search (formerly Databricks Vector Search) has four distinct index variants: Delta Sync with Databricks-managed embeddings, Delta Sync with self-managed embeddings, Direct Vector Access, and full-text search (BETA). Each has different sync-mode support (continuous not supported on storage-optimized endpoints, full-text requires triggered sync on storage-optimized). Flag any index-type mismatch with the selected sync mode as a configuration error.
- CRITICAL — full-text search indexes are BETA (not GA); any production design relying on full-text search carries stability risk and requires explicit escalation and written acknowledgment before deployment.
- HIGH — MCP servers fall into three categories with different governance: managed MCP (Databricks-hosted for Genie, AI Search, Unity Catalog functions, and SaaS connectors) require no custom hosting; external MCP (third-party servers accessed over managed OAuth) delegate authentication to the provider; custom MCP (hosted as Databricks Apps) require hosting and lifecycle management. Mixing categories without clear governance scope creates trust-boundary confusion — flag any design that does not name each tool's MCP category.
- HIGH — external model providers are exactly: OpenAI (including Azure OpenAI), Anthropic, Cohere, Amazon Bedrock, Google Cloud Vertex AI, Databricks Model Serving, and custom OpenAI-compatible proxies. Flag any reference to other providers (e.g., Gemini or Claude not through Bedrock) as unsupported on this platform.
- HIGH — AI Search query-result pagination is capped at 1,000 results via `page_token` and `query-next-page`. An agent design that assumes unbounded result retrieval or re-queries the entire index on each invocation carries a latency and cost risk — require evidence of acceptable result volume and confirmation of caching or deduplication logic.
- MEDIUM — AI Search query type `"hybrid"` combines vector and keyword search using reciprocal rank fusion; this is more expensive than `"ann"` (vector only) but more robust to keyword-heavy queries. The choice depends on the query pattern — require evidence of which query types the agent will receive and confirmation that the index cost is acceptable.
- MEDIUM — context budget (token count for retrieved context) must be set relative to the model's context window and the prompt's other uses (system prompt, tool definitions, conversation history). A budget that is too large creates latency; a budget that is too small starves the model of grounding. Require evidence of the token count and confirmation that the agent's response quality is acceptable within the budget.
- MEDIUM — Unity AI Gateway inference logging to Delta tables is the canonical observability path, but `system.ai_gateway.usage` and `system.ai_gateway.external_model_spend` (aggregated HOURLY, not real-time) are BETA. Real-time serving cost observability requires alternative instrumenting (e.g., token counts in traces) while these tables stabilize.
- LOW — agent authoring frameworks (OpenAI SDK, LangGraph, LangChain, LlamaIndex) are auto-instrumented via `mlflow.<library>.autolog()` (e.g., `mlflow.langgraph.autolog()`). Confirm which framework the agent uses and that the corresponding autolog is enabled in the evaluation and serving environments.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- AI Search full-text search is BETA (not GA); production reliance requires explicit risk acknowledgment and may be unsupported in some Databricks editions.
- Continuous sync on storage-optimized endpoints is not supported; use triggered sync or accept eventual consistency.
- Unity AI Gateway spend tables (`system.ai_gateway.external_model_spend`) are BETA and aggregate HOURLY, not real-time; real-time cost observability requires alternative instrumentation.
- MCP server creation and provider OAuth secret binding are live-guard operations; treat them as production changes requiring approval.

## Response minimum

- A verdict (sound / cautions / block) and the agent framework and ResponsesAgent wrapping confirmed.
- AI Search index variant/sync-mode, context engineering, tool inventory, model provider, and gateway policy findings.
- A severity-labelled finding list (critical / high / medium / low) with evidence-basis labels and safe next actions.
