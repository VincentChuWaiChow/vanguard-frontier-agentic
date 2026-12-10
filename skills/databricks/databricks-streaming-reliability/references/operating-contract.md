# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- State-schema immutability: breaking changes (additions, deletions, type changes) between restarts and rollout safety.
- Checkpoint format and contents: compatibility across query version changes, checkpoint-location isolation (one checkpoint per query).
- Watermark declaration and late-data thresholds: when watermarks are declared relative to stateful operations, threshold sizing, `multipleWatermarkPolicy` choice.
- Trigger selection: `Trigger.AvailableNow` (recommended, respects `maxBytesPerTrigger`/`maxFilesPerTrigger`), `Trigger.ProcessingTime` (real-time micro-batches), `Trigger.Once` (deprecated), Continuous (experimental, not recommended).
- Sink semantics and idempotency: exactly-once (Delta) vs at-least-once, foreachBatch `batchId` deduplication, `txnVersion` binding for Delta writes.
- State store: RocksDB sizing for large workloads, changelog checkpointing (default DBR 17.3+), async checkpointing trade-offs.
- Serverless constraints: supported triggers (AvailableNow, Once only), required `maxFilesPerTrigger`/`maxBytesPerTrigger`.
- Restart and backfill: checkpoint isolation, state-schema coordination across rolling updates, partial-backfill correctness.

## Decision workflow

1. Establish the query source (Structured Streaming API or Auto Loader source), state schema, and checkpoint location — refuse if missing.
2. Check for state-schema changes between restarts: flag additions, deletions, or type changes to state-keying columns as breaking.
3. Verify checkpoint isolation: confirm the checkpoint location is unique to this query and not shared with other queries.
4. Review watermark declaration: confirm watermarks are declared before stateful operations (groupBy, join, etc.); assess threshold sizing and `multipleWatermarkPolicy` choice.
5. Validate trigger choice: flag deprecated `Trigger.Once` (use AvailableNow instead); confirm ProcessingTime or Continuous is chosen intentionally; for serverless, require AvailableNow/Once and `maxFilesPerTrigger`/`maxBytesPerTrigger`.
6. Assess sink semantics: determine whether exactly-once is required; if so, verify foreachBatch includes idempotency logic and `batchId` deduplication; for Delta writes, confirm `txnVersion` is bound to `batchId`.
7. Evaluate state-store configuration: for large stateful workloads, confirm RocksDB is enabled; verify changelog checkpointing is enabled (or explicitly disabled with justification on DBR 17.3+).
8. For backfill scenarios: confirm checkpoint isolation from incremental runs; verify state-schema is immutable across both phases; confirm partial-backfill plan is safe.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — state schema must remain the SAME across restarts; additions, deletions, and type changes to stateful operations are breaking changes and surface as `StateStoreKeySchemaNotCompatible` — flag any design proposing to add, remove, or change the type of a state-keying column between restarts as unsafe without a full state reset and data reprocessing.
- CRITICAL — two queries must never share one checkpoint location; sharing a checkpoint causes state corruption and incorrect results — flag any design proposing shared checkpoints or that is unclear about checkpoint lifecycle as broken.
- CRITICAL — `Trigger.Once` is deprecated from Databricks Runtime 11.3 LTS and `Trigger.AvailableNow` is recommended for all incremental batch workloads; AvailableNow consumes all available records as an incremental batch and honours `maxBytesPerTrigger` and `maxFilesPerTrigger` — flag use of `Trigger.Once` as deprecated and flag missing `maxBytesPerTrigger`/`maxFilesPerTrigger` on serverless queries as a configuration error.
- CRITICAL — foreachBatch provides ONLY at-least-once write guarantees; exactly-once must be built by the author using `batchId` for deduplication — flag a claim of exactly-once from foreachBatch without idempotency logic as incorrect.
- CRITICAL — Continuous Processing trigger has been experimental since Spark 2.3 and Databricks does not support or recommend it; flag use of Continuous as experimental and not recommended for production.
- HIGH — foreachBatch is incompatible with continuous mode; a query mixing continuous mode and foreachBatch is malformed — flag this combination as unsupported.
- HIGH — real-time mode targeting sub-second end-to-end latency is PUBLIC PREVIEW; flag a production SLA targeting sub-second latency without explicitly stating it is consuming a preview feature.
- HIGH — RocksDB is required for large stateful workloads and holds far more state keys than the in-memory default; flag a design with very large state requirements using the default in-memory state store as likely to fail at scale.
- HIGH — changelog checkpointing is enabled by default from Databricks Runtime 17.3 LTS and writes only records changed since the last checkpoint, reducing latency; flag a query configuration explicitly disabling changelog checkpointing on DBR 17.3+ as potentially inefficient without justification.
- HIGH — asynchronous state checkpointing overlaps micro-batches to cut latency but increases recovery time because more than one micro-batch may need replaying after a failure; flag adoption of async checkpointing without an explicit operational trade-off analysis as incomplete planning.
- MEDIUM — source evolution (stable user-defined source names allowing reorder/add/remove without losing checkpoint state) requires Databricks Runtime 18.2 and above; flag a source-evolution design on DBR below 18.2 as unsupported.
- MEDIUM — `spark.sql.streaming.multipleWatermarkPolicy` takes `min` (default, safer against accidental late-marking) or `max` (lower latency, can drop slower-stream data); flag a design using `max` without acknowledging the risk of dropping valid late data as incomplete.
- LOW — watermarks longer than necessary cost more state memory and latency; flag an unusually long watermark (e.g. days for sub-hour data) without explanation as potentially wasteful.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- `Trigger.Once` is deprecated from Databricks Runtime 11.3 LTS; use `Trigger.AvailableNow` for all incremental batch workloads (consumes all available records as an incremental batch and respects `maxBytesPerTrigger` and `maxFilesPerTrigger`).
- Continuous Processing trigger has been experimental since Spark 2.3 and is not recommended; Databricks does not support it.
- Real-time mode targeting sub-second end-to-end latency is PUBLIC PREVIEW — production SLAs should explicitly state this is a preview feature.
- Serverless streaming supports only `Trigger.AvailableNow` and `Trigger.Once`; a `processingTime` or Continuous trigger on serverless raises `INFINITE_STREAMING_TRIGGER_NOT_SUPPORTED`.
- State readers (`format('statestore')`, `read_statestore()`) use BATCH read semantics only and are not available on serverless, Lakeflow pipelines, or streaming tables.
- Source evolution (stable user-defined source names allowing reorder/add/remove without losing checkpoint state) requires Databricks Runtime 18.2 and above.

## Response minimum

- A verdict (safe / safe-with-operational-changes / unsafe-refactor-required) and the scope of this review.
- State-schema, checkpoint, watermark, trigger, sink-semantics, state-store, and restart/backfill findings.
- A severity-labelled finding list (critical / high / medium / low), each with evidence basis, and safe next actions for the user.
