# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- Agent code or architecture diagram showing framework and ResponsesAgent interface.
- AI Search index metadata: variant, sync mode, embedding model, and expected query volume and result size.
- Context engineering specification: chunking strategy, grounding data selection, token count budget, and prompt template.
- Tool list: function names and catalogs/schemas, MCP server URLs or managed types, and privilege requirements.
- Model provider: vendor, account or API-key scope, and any custom endpoint URL if using a proxy.
- Unity AI Gateway policy configuration: rate limits, traffic rules, content policy, and logging destination.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Required before recommending a retrieval call, an index configuration, or an agent authoring interface. The product was renamed from Databricks Vector Search to Databricks AI Search and the client surface is version-sensitive, so a remembered signature is a liability.
- Corroborated via Context7 for this skill: `index.similarity_search(...)` accepting `query_text`, `query_vector`, `columns`, `num_results`, `filters` and `reranker`; Context7's Databricks documentation uses the 'AI Search' naming.
- NOT corroborated by Context7 and therefore carried on Databricks documentation alone: the `query_type` parameter on the Python client (Context7 surfaced `query_type` only in the SQL form, e.g. `query_type => 'HYBRID'`), and the explicit four-way index-type taxonomy. State which source backs the claim when a user's call fails, and prefer verifying against the installed client.
- Databricks service behaviour — MCP server categories, Unity AI Gateway policy, endpoint governance — is never a Context7 question. If Context7 is not exposed, say so and label the version-sensitive API claim `unknown` rather than answering from memory.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
