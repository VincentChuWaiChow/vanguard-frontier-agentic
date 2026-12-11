# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The pipeline source file(s) or a description of the pipeline structure, tables, and their purpose.
- The table schema and any existing expectations (Python decorators, constraint declarations).
- A list of known quality requirements or SLAs (e.g. 100% NOT NULL, 99% unique keys, freshness within 1 hour).
- Lakehouse Monitor configuration (if it exists) or a description of what should be monitored (profile metrics, drift detection, freshness).
- For event-log interrogation: sample event-log queries or a description of which diagnostics the user needs (lineage, data-quality results, progress).

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Required: Fetch current Lakeflow Spark Declarative Pipelines expectations documentation (`@dp.expect_or_drop`, `@dp.expect_or_fail`, violation modes, semantic impact) when the user asks about expectation syntax or behavior.
- Required: Fetch current Lakehouse Monitoring documentation when confirming profile-metric names, drift-metric distance functions, freshness anomaly detection behavior, and system-table names and preview status.
- Required: Fetch current Databricks system-tables documentation when querying event logs, retention windows, or referencing system tables (`system.lakeflow.pipelines`, `system.data_quality_monitoring.table_results`, preview status).
- Not required: Third-party data-quality platforms or monitoring services — focus on Databricks native capabilities.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
