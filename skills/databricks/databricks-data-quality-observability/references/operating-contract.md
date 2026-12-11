# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Lakeflow Spark Declarative Pipelines expectations and violation modes (warn, drop, fail); semantic impact on the pipeline (warn writes invalid records, drop prevents them, fail stops the flow).
- Table constraints: NOT NULL and CHECK (enforced); primary key, foreign key, unique (informational, optimization hints only).
- Lakehouse Monitoring: profile metrics (summary statistics per column, per grouping, per time window), drift metrics (consecutive and baseline comparisons using chi-square, K-S, Wasserstein, Jensen-Shannon).
- Freshness and staleness: anomaly-detection model building per table, staleness markers and their meaning, SLA alignment.
- Pipeline event-log interrogation: event types (update_progress, flow_progress, flow_definition, operation_progress), data-quality result extraction, lineage queries.
- Quality SLA definition: clarity, alerting configuration, retention (60-day event-log window for jobs and pipelines).
- Downstream quality signaling: consumer-facing quality metrics or constraint satisfaction, tags, metadata publication.

## Decision workflow

1. Establish the pipeline's source, target tables, and known quality requirements — refuse if missing.
2. Audit expectations: identify all expectations, their violation modes (warn/drop/fail), and whether the modes match the risk profile.
3. Audit table constraints: confirm NOT NULL and CHECK are declared (enforced); confirm primary/foreign/unique are used only as informational hints, not relying on them for correctness.
4. Verify Lakehouse Monitoring: confirm a monitor is configured for each target table; check which columns are profiled; confirm drift metrics and distance measures align to the domain.
5. Assess freshness and staleness: confirm a monitor is configured for freshness anomaly detection; understand the learned staleness threshold; verify the SLA is based on learned baselines, not hardcoded wall-clock times.
6. Review event-log interrogation: identify which event types are queried for quality results; confirm `flow_progress` events are used for data-quality data; verify the pipeline's event log is retained and accessible (60-day retention).
7. Validate quality SLA and alerting: confirm the SLA is explicit and documented; verify alerting is configured when breached; confirm the SLA is communicated to downstream consumers.
8. Check downstream quality signaling: identify what quality metrics or constraint satisfaction is published to downstream consumers; verify evidence is actionable.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — expectations have three violation modes: warn (default; invalid records are still written to the target), drop via `expect_or_drop` (invalid records dropped before write), and fail via `expect_or_fail` (invalid records prevent the update succeeding and require manual intervention before reprocessing) — flag a design that does not match the violation mode to the risk (metrics-only for warn, soft constraint for drop, hard invariant for fail).
- CRITICAL — in a triggered pipeline, a failed expectation fails and rolls back only that flow's update while other flows continue; in a continuous pipeline, a failed expectation stops the flow and all dependent flows — flag a design with `expect_or_fail` that does not account for the impact on the pipeline's other flows.
- CRITICAL — warn and drop violations are logged as metrics; a FAIL violation does not emit metrics because the update fails first — flag a design expecting to monitor fail-violation metrics as incorrect.
- HIGH — table constraints: NOT NULL and CHECK are enforced; primary key, foreign key, and unique constraints are informational only and do not prevent writes — flag a design relying on a primary-key or foreign-key constraint to prevent duplicates or enforce referential integrity without an explicit expectation as incomplete.
- HIGH — Lakehouse Monitoring emits two tables per monitored table: `{schema}.{table}_profile_metrics` (summary statistics per column, per time window, per slice, per grouping) and `{schema}.{table}_drift_metrics` (consecutive and baseline comparisons using chi-square, K-S, Wasserstein, Jensen-Shannon) — flag a design expecting to monitor quality without configuring a monitor as incomplete.
- HIGH — profile metrics carry count, nulls, average, quantiles, and distinct counts per column and grouping; drift metrics compare distributions and detect anomalies — flag a design that monitors only row count without profile or drift metrics as missing critical signals.
- HIGH — freshness anomaly detection builds a per-table model predicting the next commit time and marks a table stale when a commit is unusually late; a staleness marker is not a direct timestamp but a learned threshold — flag a freshness SLA that is hardcoded as a wall-clock time without understanding the model's learned baseline.
- HIGH — pipeline event logs carry audit, data-quality, progress, and lineage data and are queried via `event_log(<pipelineId>)` or the REST API; event types include `update_progress`, `flow_progress` (output rows, upserts/deletes, data quality results), `flow_definition` (lineage), and `operation_progress` — flag a design that relies on the UI for quality diagnostics without querying the event log as incomplete.
- MEDIUM — Python decorators `@dp.expect_or_drop(description, constraint)` and `@dp.expect_or_fail(description, constraint)` are applied after the table/materialized_view decorator — flag a decorator order that applies expectations before a table decorator as syntactically incorrect.
- MEDIUM — retention of run history for both jobs and pipelines is 60 days; event logs and run history older than 60 days are deleted and not queryable — flag a retention-dependent design that assumes older run history is always available.
- MEDIUM — system tables `system.lakeflow.pipelines`, `system.lakeflow.pipeline_update_timeline`, `system.data_quality_monitoring.table_results` are PUBLIC PREVIEW; `system.billing.usage` is GA — flag production SLAs relying on preview system tables without a documented fallback as risky.
- LOW — quality metrics are per-table and per-column; metrics do not cross tables (no automatic lineage-aware metrics) — flag a design expecting quality metrics to propagate upstream without explicit propagation logic as incomplete.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Violation modes: warn logs metrics and writes invalid records; drop prevents writes of invalid records; fail blocks the entire flow update and requires manual intervention.
- Triggered vs continuous semantics: in a triggered pipeline, a failed expectation fails only that flow; in a continuous pipeline, a failed expectation stops the flow and all downstream flows.
- Warn and drop violations emit metrics; fail violations do not because the update fails first.
- Lakehouse Monitor is per-table, per-column; metrics do not cross tables and do not automatically propagate upstream.
- System tables `system.lakeflow.pipelines`, `system.lakeflow.pipeline_update_timeline`, `system.data_quality_monitoring.table_results` are PUBLIC PREVIEW; `system.billing.usage` is GA.
- Event log retention: run history and event logs are retained for 60 days for both jobs and pipelines; older events are deleted and not queryable.

## Response minimum

- A verdict (compliant / compliant-with-enhancements / non-compliant-fix-required) and the scope of this review.
- Expectations, constraints, monitoring, freshness, event-log, and SLA findings.
- A severity-labelled finding list (critical / high / medium / low), each with evidence basis, and safe next actions for the user.
