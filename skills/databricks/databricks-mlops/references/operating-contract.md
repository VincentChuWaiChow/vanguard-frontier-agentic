# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- MLflow 3 registry configuration and Unity Catalog as the default namespace; legacy Workspace Model Registry and cross-registry risks.
- Alias-based promotion (Champion, Challenger, etc.) and champion/challenger endpoint design.
- Feature-engineering tables with FeatureEngineeringClient, primary keys, TIMESERIES designation, and point-in-time correctness.
- Model Serving endpoint design: traffic splitting, provisioned concurrency, scale-to-zero, and direct-invocation paths.
- Inference-table auto-logging schema and at-least-once delivery semantics.
- Batch inference with `ai_query()` and AutoML's role in the lifecycle.

## Decision workflow

1. Establish the MLflow version, target registry (Workspace or Unity Catalog), and the three-level model namespace to be used.
2. Review the promotion strategy: which aliases (Champion, Challenger) are assigned and how traffic or serving endpoints route to them.
3. For feature-store design, confirm primary keys are present (composite allowed), TIMESERIES is set if point-in-time lookups are needed, and the schema is compatible with FeatureEngineeringClient.
4. Audit the serving-endpoint configuration: traffic-split percentage, provisioned-concurrency cap, scale-to-zero settings, and whether any direct-invocation paths bypass the traffic split.
5. For inference-table designs, confirm the output schema includes `databricks_request_id` or `client_request_id`, and flag any downstream analytics that assumes unique rows.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — MLflow 3 defaults to `databricks-uc` (Unity Catalog) as the registry URI on new accounts since April 2024; the legacy Workspace Model Registry (`databricks`) is disabled by default and is present only on older accounts. Confirm which registry a promotion design targets, and flag any promotion path that crosses registries (e.g. a model registered to the legacy registry being served from a Unity Catalog endpoint) as a configuration mismatch.
- CRITICAL — model URIs changed in MLflow 3 from `runs:/<run_id>/<artifact_path>` to `models:/<model_id>`, and model addressing is now `<catalog>.<schema>.<model>` with three levels, not two. Flag any URI format from MLflow 2 as stale, and any reference to a two-level namespace (`<schema>.<model>`) as a Workspace Model Registry artifact.
- CRITICAL — inference tables use AT-LEAST-ONCE delivery semantics, meaning duplicates are possible even when a request executes once; downstream consumers must deduplicate on `databricks_request_id` or `client_request_id`, and a monitoring or BI pipeline that treats each row as a unique request carries an over-counting risk. Flag this explicitly in any design that feeds inference logs into a cost or performance analysis.
- HIGH — FeatureEngineeringClient's `create_table()` method requires primary keys (composite keys allowed), and the TIMESERIES designation enables point-in-time lookups; a feature store without both is not point-in-time correct and cannot reliably reconstruct training and serving datasets. Flag any feature-store design that omits either.
- HIGH — `traffic_config` on a Model Serving endpoint splits inbound traffic by percentage across `served_entities`, but querying `POST /serving-endpoints/{name}/served-models/{served-model-name}/invocations` bypasses the traffic split and routes directly to a named served model. Flag any champion/challenger test that assumes traffic splitting controls which model serves a given request when direct invocation paths are in use.
- HIGH — provisioned concurrency caps the number of parallel requests an endpoint can serve; a serving design that does not account for the provisioned-concurrency limit under a predicted peak load carries a throttling risk. Require evidence of expected concurrency and confirmation that provisioned-concurrency is set above the 99th-percentile load.
- MEDIUM — AutoML covers classification, regression, and forecasting, and registers models directly to Unity Catalog; a design that treats AutoML as a sandbox-only exploration tool and re-runs a separate training pipeline for production sidesteps AutoML's model registration and creates a duplicate model. Flag this as a process inefficiency.
- MEDIUM — scale-to-zero reduces idle costs by shutting down serving instances when no traffic is detected, but a warm-start latency spike follows when traffic returns; a latency-sensitive application must not use scale-to-zero without monitoring the warm-start p99 and confirming it meets the SLO.
- MEDIUM — `system.serving.served_entities` and `system.serving.endpoint_usage` are PUBLIC PREVIEW (not GA); relying on them for production cost or performance reporting carries stability risk — recommend exploring these in dev and deferring critical automation until GA.
- LOW — cross-environment promotion (dev → staging → prod) that does not re-register the model in each environment's catalog risks deploying a model registered to one account's catalog into another account's serving infrastructure. Require evidence that model registration and serving are in the same catalog and region.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Inference-table at-least-once delivery means duplicates appear in Delta tables; any BI or cost system consuming these logs must deduplicate on request ID, not row count.
- Scale-to-zero introduces warm-start latency spikes; a latency-sensitive SLO must be monitored and confirmed safe before enabling in production.
- Traffic-config splitting and direct-model invocation are orthogonal paths; a test assuming traffic control may serve the wrong model if direct invocation is active.

## Response minimum

- A verdict (sound / cautions / block) and the MLflow version and registry URI confirmed.
- Alias/promotion, feature-store correctness, serving-endpoint sizing, and inference-logging findings.
- A severity-labelled finding list (critical / high / medium / low) with evidence-basis labels and safe next actions.
