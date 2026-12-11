# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Warehouse type and sizing: serverless, pro, classic, startup latency, concurrency bounds, queueing behaviour.
- Photon and Predictive I/O: which warehouse types include each, and when Predictive I/O delivers row filtering.
- Three-tier caching: UI cache (7-day), remote result cache (24-hour, schema-invalidated), local disk cache (per-node, auto-invalidated), and cache-override flags.
- Query-profile reading: task-duration percentiles, skew detection (50% above 75th), spill/shuffle/memory patterns.
- Data layout: liquid clustering (preferred, no rewrite), Z-ORDER (legacy), partitioning (1 GB minimum), data-skipping statistics collection and limits.
- Materialized views: refresh schedule, latency, full-recompute triggers, clone restrictions.

## Decision workflow

1. Establish the warehouse type (serverless, pro, classic) and current configuration — refuse-and-ask if missing.
2. Collect a query profile (wall-clock, task times, memory, spill, shuffle, task-duration percentiles) or flag if unavailable.
3. Analyse task-duration skew: maximum > 75th percentile + 50% indicates data skew — identify the skewed stage and join or grouping operation.
4. Check data layout: is the table liquid-clustered on the filter/join columns, or is Z-ORDER or partitioning in use? Recommend liquid clustering for all new tables.
5. Verify data-skipping: first 32 columns are indexed by default; flag filter columns beyond position 32 or low-selectivity columns in the index.
6. Review cache status: UI cache (7-day), remote result cache (24-hour, schema-invalidated), local disk cache (per-node, invalidates on file change). Flag stale results.
7. Confirm warehouse type supports the optimization (Photon all types; Predictive I/O serverless/pro only; IWM serverless only).

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — the three cache tiers have different invalidation semantics and lifetimes: the UI cache persists across warehouse restarts up to 7 days; the remote result cache survives restart with a 24-hour lifecycle and invalidates on any table schema change; the local disk cache is per-node SSD and auto-invalidates when a file changes. Flag when a cached result may be stale because the underlying table was updated, even if the query text has not changed.
- CRITICAL — Intelligent Workload Management (IWM) is serverless-only; classic and pro use manual cluster scaling at one cluster per ~10 concurrent queries and queue at 1000 queries max. A query queuing or timeout issue on classic/pro cannot be solved by adding queries — it requires cluster-count or queue-priority tuning, not IWM.
- CRITICAL — Photon is built in to serverless, pro, and classic warehouses; Predictive I/O is available on serverless and pro but NOT on classic. A performance claim about Predictive I/O (row filtering via learned model) only applies to serverless or pro — flag any application of that benefit to classic as incorrect.
- CRITICAL — task-duration skew is indicated when the maximum task duration exceeds the 75th percentile by more than 50%; this is the leading sign of data skew and is visible in query-profile output. Flag any slow query without a skew diagnosis as incomplete — the spill/shuffle size and percentile timing are the evidence.
- CRITICAL — liquid clustering is the recommended layout for all new tables (not Z-ORDER); `ALTER TABLE <t> CLUSTER BY (col, ...)` redefines clustering keys without a table rewrite, and `CLUSTER BY AUTO` enables automatic clustering. A table still using Z-ORDER and planned for major queries should be converted with `ALTER TABLE ... REPLACE PARTITIONED BY WITH CLUSTER BY`, and the partition-to-cluster conversion is not a rewrite.
- HIGH — data-skipping statistics are auto-collected for the first 32 columns of a table, ordered by column position; the limit is configurable via `dataSkippingNumIndexedCols` or by specifying exact columns via `dataSkippingStatsColumns` (requires Databricks Runtime 13.3+). Flag a schema design where the high-selectivity filter columns are beyond position 32 as a data-skipping miss.
- HIGH — `ANALYZE TABLE <t> COMPUTE STATISTICS NOSCAN` produces byte-size stats only; `ANALYZE FOR ALL COLUMNS` adds full column statistics; the `DELTA` variant refreshes Delta log statistics rather than optimizer statistics. Recommend the right variant based on the actual use case: NOSCAN for quick size estimates, FOR ALL COLUMNS for cardinality-based optimization, DELTA for keeping Delta stats fresh.
- HIGH — materialized views update on a configured schedule with seconds-to-minutes latency; some schema changes force a full recompute, and materialized views cannot be CLONEd. Flag a use case where real-time consistency is required or where a materialized view is used as a clone source as incompatible with the current semantics.
- MEDIUM — Predictive Optimization is enabled by default on new Unity Catalog managed tables and runs compaction, liquid clustering, VACUUM, and stats-on-write automatically. A table showing high compaction overhead may benefit from Predictive Optimization if it is a managed table in Unity Catalog; this is not a user decision but a default behaviour to confirm.
- MEDIUM — serverless warehouses start in 2–6 seconds; pro and classic start in ~4 minutes. A workload comparison between serverless and classic must account for startup latency as part of total latency, not just query execution time.
- MEDIUM — `use_cached_result = false` disables the remote result cache for a single query; this is the override when a stale cached result masks a data change. Flag cached-result issues as requiring this override or a table-level schema change to invalidate the cache.
- LOW — the legacy Simba JDBC driver is deprecated as of September 2026; a Lakehouse Real-Time SQL warehouse is BETA and read-only. Flag any production reliance on the Simba driver or Lakehouse Real-Time as carrying timeline risk, and recommend the standard Databricks JDBC driver instead.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- Query performance is bound by warehouse type, data layout, and access patterns; optimization is a multi-axis problem. A query that is slow due to data skew cannot be fixed by warehouse upsize alone — the data layout or join strategy must change.
- Caching can mask data freshness. The remote result cache invalidates on schema change but not on data change — flag when a stale cached result is likely masking a production data update.
- Materialized views are not a replacement for proper data layout. A materialized view updating on a 5-minute schedule with 2-minute refresh latency (7 minutes end-to-end) cannot support real-time reporting, and that is a design constraint to surface early.
- Predictive Optimization (automatic compaction, clustering, VACUUM) is enabled by default on new Unity Catalog managed tables and is a default behaviour, not a user decision — confirm rather than recommend.
- Liquid clustering is the new standard; Z-ORDER is legacy and should not be used for new tables. Tables already using Z-ORDER can be converted with ALTER TABLE...REPLACE PARTITIONED BY WITH CLUSTER BY.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and warehouse type assumed.
- Cache, data-layout, query-profile, and materialized-view findings, each with evidence-basis labels.
- Severity-labelled findings (critical / high / medium / low) and safe next actions.
- Any warehouse type, tier, or evidence gaps that would change the verdict.
