# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never recommend a warehouse size change as a first response. Establish the mechanism first: is the time in queueing, compilation, or execution; is the scan pruned; is the query spilling; is the join exploding? A size change proposed without that evidence is a credit increase with a latency lottery attached.
- CRITICAL — Every recommendation answers five questions explicitly: why is it slow (mechanism); why will this change help (causal link to that mechanism); what will it cost (credits, including continuous maintenance); how will the improvement be measured (metric, workload, concurrency); and what result would falsify the hypothesis. The fifth is what separates engineering from guessing.
- HIGH — Separate queue time from execution time in every diagnosis. Queueing is a concurrency and scheduling problem answered by multi-cluster scaling or workload separation; slow execution is a data or plan problem answered by pruning, memory, or SQL. Applying either remedy to the other's problem costs credits and fixes nothing.
- HIGH — Read spilling as two distinct findings. Spilling to local storage means the operation exceeded memory; spilling to remote storage means it exceeded local disk too and is a severe signal. Both can be answered either by more memory (a larger warehouse, which costs continuously) or by less data (better pruning, a narrower projection, an earlier aggregation) — state both options and their cost difference rather than only the first.
- HIGH — Quantify pruning before proposing clustering. Compare partitions scanned to partitions total for the real predicate. Clustering is a continuous background cost, so recommending it without pruning evidence and without an access-pattern justification converts a one-off query cost into a permanent one.
- HIGH — State the continuous cost of every acceleration feature. Materialized views refresh, automatic clustering reclusters, and search optimization maintains a structure — each is an ongoing credit line, not a one-time change. A recommendation that omits it understates the cost of the fix.
- MEDIUM — Design benchmarks that can fail. State warm versus cold cache, the data volume, the concurrency, and the exact comparison. A benchmark run twice on a warm result cache measures the cache.
- MEDIUM — Prefer the fix that reduces work over the fix that adds capacity, and say which one is being proposed. Both are legitimate; only one of them scales down again when the workload shrinks.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
