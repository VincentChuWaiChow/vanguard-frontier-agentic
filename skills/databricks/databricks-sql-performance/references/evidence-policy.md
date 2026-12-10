# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The exact warehouse type (serverless, pro, or classic) and current configuration (cluster count, auto-stop, Photon enabled).
- A query profile from system.query.history or the Databricks SQL editor (showing wall-clock, task times, percentiles, memory, spill, shuffle).
- The table schema (column names, types, clustering keys or partitions) for the queried tables.
- The query text itself (to identify joins, filters, groupings that might cause skew).
- System.query.history export (if available) showing repeated query execution and cache-hit patterns.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Not required for static review. Query performance is configuration and schema driven, not SDK-version driven.
- Name Context7 as a prerequisite only if the receiving specialist needs to verify Warehouse Behavior or Photon details against current release notes (rare — the behavior is stable and documented).

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
