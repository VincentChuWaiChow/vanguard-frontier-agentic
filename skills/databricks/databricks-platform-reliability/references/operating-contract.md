# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Job and pipeline execution controls: timeout per-retry semantics, retry policies, continuous-job constraints, task dependencies, and cascade-failure prevention.
- Cluster policies: constraint types, policy composition, and reliability guardrails.
- Instance pools: minimum-idle behavior, autotermination, and cost implications.
- System tables: GA/PUBLIC PREVIEW status, schema details, event-date versus event-time filtering.
- Incident evidence: run-history retention (60 days), log preservation, and post-incident investigation readiness.
- Disaster recovery: managed DR design, RPO/RTO targets, failover-test schedule, and rollback planning.
- Quota and rate-limit headroom: workspace limits, simultaneous-task limits, API request-rate limits.

## Decision workflow

1. Establish the scope of the reliability review: compute, jobs, pipelines, disaster recovery, or incident investigation.
2. For job/pipeline reliability: check timeout configuration and verify it applies per retry, not globally; confirm retries are configured only for non-continuous jobs.
3. For incident preservation: identify which system tables are available (GA/PUBLIC PREVIEW status), their schema, and retention windows; confirm a log-preservation plan exists for beyond-60-day analysis.
4. For disaster recovery: confirm managed DR is in place or assessed; if DIY, flag as not-recommended; verify failover test schedule (quarterly) and rollback readiness.
5. For quota headroom: identify current consumption from `system.billing.usage` or logs and calculate margin to limits; flag any workload approaching a limit.
6. Gather cluster-policy configuration and verify constraints are consistent (no conflicts between fixed, forbidden, allowlist); flag any malformed policies.
7. Check instance-pool configuration: identify minimum-idle instances and confirm the standing-cost impact is acknowledged and budgeted.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — system tables are divided by GA, PUBLIC PREVIEW, and experimental status: GA tables (audit, compute clusters/warehouses, billing, alerts) are production-safe; PUBLIC PREVIEW tables (compute instance events/pools, lakeflow jobs/pipelines/updates, query history, network rules, alert evaluation) are not GA and may change; experimental tables are internal only. Flag any reliability design that depends on a PUBLIC PREVIEW system table without acknowledging its non-GA status.
- CRITICAL — when both a timeout and retries are configured on a job task, the timeout applies to EACH retry individually, not to the aggregate retry count; a task with 3 retries and a 30-minute timeout can run up to 120 minutes if each retry times out. Flag any timeout calculation that treats the timeout as a global bound across all retries.
- CRITICAL — continuous jobs cannot use task dependencies or retry policies; they only support exponential backoff. A configuration that attempts to add retries or dependencies to a continuous job is invalid and will error at runtime. Flag any such configuration as incompatible.
- HIGH — minimum-idle instances in an instance pool never terminate, even if the autotermination timeout is exceeded; they are a standing-cost floor. A cost analysis that assumes idle instances terminate is incorrect. Flag any idle-instance reserve without explicit acknowledgement of its standing-cost impact.
- HIGH — run history for both jobs and pipelines is retained for exactly 60 days; older runs are purged. A reliability design or incident investigation that depends on historical run data beyond 60 days cannot access that evidence. Flag any incident-preservation plan that relies on the workspace to retain run history beyond this window.
- HIGH — disaster recovery in Databricks is continuously replicated metadata and data (managed DR recommended) plus stable failover URLs and account-console failover orchestration; DIY DR (manual replication, backup scripts) is not recommended and introduces delay and configuration drift risk. Flag any disaster-recovery design that relies on DIY replication without a managed-DR alternative assessment.
- HIGH — failover testing discipline requires quarterly full failover tests and monthly runbook validation; a disaster-recovery plan with no test schedule or a test schedule run on an ad-hoc basis (not quarterly) is untested and failure-risky. Flag any failover plan without a documented test schedule.
- MEDIUM — cluster policies use constraint types that compose (fixed overrides other constraints, forbidden prevents a key, allowlist/blocklist restrict values, regex matches patterns, range sets numeric bounds, unlimited removes a bound). A policy that has conflicting constraints (e.g., both `forbidden` and `fixed` on the same key) is malformed. Flag any policy with constraint conflicts.
- MEDIUM — when filtering system-table events, use `event_date` rather than `event_time` for query performance; `event_time` filtering scans all records, while `event_date` partitioning accelerates queries. A long-running query over system-table events that filters on `event_time` is inefficient and should use `event_date` instead.
- LOW — workspace and account limits are strict and enforced at runtime: 1,000,000 tables per metastore, 10,000 tables per schema, 32,768 columns per table, 10,000 schemas per catalog, 1,000 catalogs per metastore, 1,000 SQL warehouses per workspace, 12,000 simultaneous running tasks, 10,000 jobs per hour. Approaching a limit requires a capacity plan, not a workaround. Flag any reliability design that depends on circumventing a limit rather than expanding capacity or refactoring the workload.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- A job or pipeline can pass structure review but still fail at runtime if the target compute pool is exhausted, the workspace quota is hit, or a dependent resource is missing. This review covers configuration and evidence access; runtime resource contention is validated only at execution time.
- Disaster recovery requires active management: managed DR replication must be enabled, failover URLs must be configured, and failover tests must be scheduled and executed. A managed-DR design document without ongoing operational discipline (test schedule, runbook reviews) is a plan, not an active recovery posture.
- System-table data is real-time operational evidence and is subject to quotas and access controls. A query that scans years of audit data can hit rate limits or timeout; incident investigation should use `event_date` filtering and targeted time windows to avoid overload.
- Minimum-idle instances in a pool are a standing cost that cannot be recovered, even if the pool is idle. A pool configured with 10 minimum-idle instances runs continuously, regardless of whether jobs are using them. This cost must be explicitly approved and budgeted.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and the reliability scope (compute / jobs / pipelines / disaster recovery / incident evidence).
- Timeout/retry/dependency findings for jobs/pipelines, with specific configurations and per-retry semantics clarified.
- System-table availability findings: GA/PUBLIC PREVIEW status, schema details, and retention windows.
- Disaster-recovery findings: managed-DR assessment, RPO/RTO targets, and failover-test schedule.
- Severity-labelled findings (critical / high / medium / low), each with evidence basis.
- Safe next actions, incident-preservation recommendations, and any required confirmations (RTO target, failover test date, current incident timeline, minimum-idle cost approval).
