# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The pipeline source file(s) or a description of the pipeline structure, medallion tier, and refresh model.
- The target Databricks tier (Community / Standard / Premium / Enterprise) to validate Predictive Optimization eligibility.
- Table metadata: clustering strategy, whether deletion vectors are in use, and Predictive Optimization enablement.
- For backfill scenarios: the checkpoint location, whether it is shared with incremental runs, and the state-schema change history across restarts.
- For Auto Loader scenarios: the ingestion volume, detection mode (directory listing vs file notification), and the current `cloudFiles.schemaEvolutionMode` setting.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Required before recommending a pipelines decorator, a Delta table-feature command, or an Auto Loader option — these are library surfaces that move, and Databricks layers its own behaviour on top of Apache Spark and Delta Lake.
- Corroborated via Context7 for this skill: `ALTER TABLE ... CLUSTER BY (col)` redefines liquid clustering keys without rewriting existing data; deletion vectors mark rows deleted without rewriting data files; `REORG TABLE ... APPLY (PURGE)` rewrites those files so a subsequent `VACUUM` can physically remove the data; `@materialized_view` defines a materialized view and `create_streaming_table` is the explicit streaming-table API.
- NOT corroborated by Context7 and carried on Databricks documentation alone: the `from pyspark import pipelines as dp` import alias, and `CLUSTER BY AUTO`. Absence from a Context7 result is uncorroborated, not disproven — say which source backs the claim rather than dropping it or asserting it flatly.
- Watch the layer boundary: Apache Spark and Delta Lake documentation describes the engine, Databricks documentation describes the managed service on top, and they can legitimately differ. Name which layer a claim comes from. If Context7 is not exposed, label the version-sensitive API claim `unknown` rather than answering from memory.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
