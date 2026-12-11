# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The query source code or a description of the Structured Streaming API operations (groupBy, join, dropDuplicates, etc.) and the state schema they maintain.
- Checkpoint configuration: the checkpoint location, whether it is shared with other queries, and the planned restart/rollout strategy.
- Target Databricks Runtime version to validate DBR-specific features (source evolution DBR 18.2+, changelog checkpointing default DBR 17.3+, AvailableNow availability).
- For foreachBatch designs: the sink type, whether `batchId` idempotency is implemented, and whether `txnVersion` binding is used for Delta writes.
- For backfill scenarios: the checkpoint strategy (separate checkpoint for backfill or shared with incremental runs) and the state-schema change plan across both phases.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Required: Fetch current Structured Streaming documentation when confirming trigger semantics, checkpoint format compatibility, state-schema rules, and DBR version requirements (AvailableNow availability, Trigger.Once deprecation, source evolution DBR 18.2+, changelog checkpointing default DBR 17.3+).
- Required: Fetch current DBR release notes when confirming whether a specific feature is available, stable, or deprecated on the target runtime.
- Not required: Databricks product announcements or launch blogs — use official docs only.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
