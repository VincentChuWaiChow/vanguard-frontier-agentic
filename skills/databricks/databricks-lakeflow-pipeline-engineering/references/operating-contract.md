# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Medallion-layer design and boundary alignment to data ownership and SLAs.
- Lakeflow Jobs orchestration, task dependencies, and DAG structure.
- Delta table layout: liquid clustering vs Z-order, partitioning, deletion vectors (DBR 15.4+), Predictive Optimization (tier-dependent).
- Auto Loader justification, detection-mode choice, schema-evolution modes (`addNewColumns`, `addNewColumnsWithTypeWidening`, `rescue`, `failOnNewColumns`, `none`), and `_rescued_data` handling.
- Materialized view versus streaming table selection per refresh cadence and correctness requirements.
- Backfill strategy: checkpoint lifecycle, state-schema immutability, restart safety.

## Decision workflow

1. Establish the pipeline's current source files (Python or SQL), table names, medallion tier, and refresh cadence — refusal-trigger if missing.
2. Validate medallion-layer boundaries against the domain and data ownership; flag tier misalignment or implicit ownership.
3. Audit Lakeflow Jobs orchestration: confirm the DAG is acyclic, dependencies are explicit in the job definition, and single-task pipelines are justified.
4. Review Delta table layout: confirm new tables use liquid clustering (not Z-order), check deletion-vector eligibility (DBR 15.4+), and verify Predictive Optimization aligns to the tier.
5. Assess Auto Loader usage: confirm ingestion volume justifies Auto Loader vs COPY INTO, validate `cloudFiles.schemaEvolutionMode` selection, and confirm `_rescued_data` is monitored.
6. Validate materialized-view vs streaming-table selection against refresh cadence and state-schema immutability (if applicable).
7. For backfill designs: confirm checkpoint isolation from incremental pipelines, state-schema immutability across restarts, and partial-backfill correctness.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — Lakeflow Spark Declarative Pipelines is the current official product name; the docs state "The product formerly known as Delta Live Tables (DLT) has been updated to Lakeflow pipelines" and existing DLT code still works without migration. Flag use of legacy naming in documentation or community code as outdated but not broken.
- CRITICAL — Auto Loader's checkpoint is stored in RocksDB and holds file offset metadata; exactly-once file processing is guaranteed by the checkpoint tracking mechanism, not by manual deduplication logic — flag a design that proposes duplicate-detection at the source level as inefficient.
- CRITICAL — materialized views are updated only when a flow upstream changes; streaming tables in continuous mode process records as they arrive, incurring micro-batch overhead and state memory cost — the choice gates runtime model (batch vs streaming) and must align to the refresh cadence and correctness requirements, not be defaulted.
- HIGH — liquid clustering is recommended for all new tables instead of Z-order because OPTIMIZE is incremental under liquid clustering, rewriting only data that needs clustering, versus a full rewrite for Z-order — flag a Z-order choice for new tables without explicit justification (e.g. backward compatibility with existing queries).
- HIGH — deletion vectors mark rows invalidated without rewriting files and require Databricks Runtime 15.4 LTS or above; flag a claim that deletion vectors work on an older DBR as unsupported.
- HIGH — Predictive Optimization runs OPTIMIZE, VACUUM, and ANALYZE automatically on Unity Catalog managed tables and is available only on Standard, Premium, and Enterprise tier; flag a design targeting it on Community Tier as misaligned.
- HIGH — Auto Loader schema inference samples the first 50 GB or first 1000 files, whichever is crossed first; samples beyond that are not inspected for new columns — flag an expectation that schema inference covers a data lake's tail without a subsequent explicit schema refresh or re-inference on historical data.
- HIGH — `cloudFiles.schemaEvolutionMode` has five values (`addNewColumns` default, `addNewColumnsWithTypeWidening`, `rescue`, `failOnNewColumns`, `none`) and when a schema is explicitly supplied, schema auto-evolution is blocked for all modes — flag a design that supplies a schema and expects columns to still be added, or that relies on `addNewColumns` without confirming no schema is explicitly set.
- HIGH — `_rescued_data` column captures type mismatches, missing columns, and case differences, preventing silent data loss; flag a design that does not inspect `_rescued_data` metrics or that lacks downstream alerting on rescues as incomplete data quality.
- MEDIUM — Lakeflow Jobs is the current official name for what was Workflows; use the new name in all new design work and documentation.
- MEDIUM — backfill and incremental pipelines must not share the same checkpoint location if they differ in processing logic; sharing a checkpoint causes state corruption and incorrect results — flag a design proposing shared checkpoints or unclear checkpoint lifecycle.
- LOW — serverless pipelines require a target catalog and schema and publish to Unity Catalog by default; flag a serverless pipeline design targeting an unmanaged external location as unsupported by the serverless model.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Lakeflow Spark Declarative Pipelines (the current name) has a Python API `from pyspark import pipelines as dp`; legacy `import dlt` still works for existing pipelines without migration. Be precise about which decorator produces what: `@dp.table()` defines a table and `@dp.materialized_view()` defines a materialized view, while an explicitly streaming target is created via `create_streaming_table` — do not assume `@dp.table()` is the streaming-table decorator, and name the intended target type in review rather than inferring it from the decorator alone. The `dp` import alias is Databricks-documented but was not corroborated by the Apache Spark Python API reference, so treat the alias as Databricks-specific until confirmed against the user's runtime.
- Deletion vectors require Databricks Runtime 15.4 LTS or above; on earlier versions, OPTIMIZE performs a full rewrite of affected files.
- Predictive Optimization is available only on Standard, Premium, and Enterprise tiers; Community-tier workspaces must handle OPTIMIZE, VACUUM, and ANALYZE explicitly.
- Serverless pipelines require a target catalog and schema and publish to Unity Catalog by default; classic all-purpose clusters are also supported.
- A pipeline source file is either Python or SQL; a single pipeline may mix Python and SQL source files, but each file holds only one language.

## Response minimum

- A verdict (align / align-with-design-changes / redesign required) and the scope of this review.
- Medallion-layer, Lakeflow Jobs, Delta table-layout, Auto Loader, and materialized-view vs streaming-table findings.
- A severity-labelled finding list (critical / high / medium / low), each with evidence basis, and safe next actions for the user.
