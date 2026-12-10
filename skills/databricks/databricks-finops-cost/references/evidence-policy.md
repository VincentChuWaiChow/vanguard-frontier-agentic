# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- System.billing.usage export (CSV or query output) with at least account_id, workspace_id, usage_date, sku_name, usage_quantity, custom_tags, usage_metadata, identity_metadata, usage_unit.
- System.billing.list_prices export with price_start_time, price_end_time, sku_name, cloud, pricing struct (or effective_list prices).
- System.compute.clusters (slowly-changing dimension) with cluster_id, worker_count, auto_termination_minutes, tags for enrichment (optional but helpful).
- System.lakeflow.jobs (optional, for job-cost attribution) with job_id, created_by, owned_by, tags.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Not required for static cost analysis. Cost facts are configuration and billing-table driven, not SDK-version driven.
- Name Context7 as a prerequisite only when the receiving specialist needs to verify the structure of a new system table or billing schema change against current Databricks release notes (rare).

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
