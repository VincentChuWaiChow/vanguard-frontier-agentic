# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The job or pipeline definition (JSON or Lakeflow declarative) showing timeout, retry, and dependency configuration.
- The cluster policy configuration (JSON) showing all constraints and their values.
- The instance-pool configuration (JSON) showing minimum-idle and autotermination-timeout settings.
- A snapshot of current system-table evidence: `system.billing.usage` (quota consumption), `system.lakeflow.job_run_timeline` or `system.lakeflow.pipeline_update_timeline` (incident logs), or `system.access.audit` (access evidence if relevant).
- The disaster-recovery plan, including RPO/RTO targets, failover test schedule, and rollback owner.
- For incident investigation: job run logs, pipeline event logs, cluster event logs, and any relevant `system.access.audit` records.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- System-table schema and availability status (GA vs. PUBLIC PREVIEW) change with Databricks releases. Before designing an incident-preservation or reliability-evidence plan, fetch the current system-tables documentation so the review reflects actual available tables and their status, not stale assumptions.
- Disaster-recovery capabilities and managed-DR availability differ by cloud and Databricks tier. Before assessing the feasibility of a managed-DR design, fetch the current disaster-recovery documentation for the target cloud and confirm managed DR is available and what RPO/RTO guarantees it offers.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
