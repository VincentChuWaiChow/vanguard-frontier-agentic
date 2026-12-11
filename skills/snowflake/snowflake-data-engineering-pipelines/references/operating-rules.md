# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never accept execution success as evidence of data correctness. Distinguish seven separate properties and never let one stand for another: the job ran; the data arrived; the data is complete; the data is valid; the data is semantically correct; the data reconciles to source; the data is fresh enough. A green run establishes only the first.
- CRITICAL — Establish idempotency for every step before recommending any retry or backfill. State what a re-run produces, what a partial failure leaves behind, and whether the step is safe to replay. A retry policy on a non-idempotent step converts a transient failure into a duplication incident.
- HIGH — Treat target lag as a business contract and measure whether it is met. Report configured lag and achieved lag separately, and follow the lag through the dependency chain: a dynamic table whose upstream is late inherits that lateness regardless of its own setting.
- HIGH — Confirm that a dynamic table's refresh is actually incremental where the design assumes it is. A query that cannot refresh incrementally falls back to a full refresh, which changes both the cost and the achievable lag, and the design usually does not notice.
- HIGH — Analyse stream consumption semantics explicitly: consuming a stream inside a transaction advances its offset on commit, so a downstream failure after that commit loses the changes unless the design accounts for it. Multiple consumers of one stream is a correctness question, not a convenience.
- HIGH — Require a reconciliation design, not a monitoring dashboard. Reconciliation compares the pipeline's output to the source on counts, control totals, and boundary conditions; monitoring tells you a job ran. The absence of reconciliation is itself the finding.
- HIGH — Analyse schema evolution from the consumer's position. State what a downstream reader sees during the change window, whether the change is additive or breaking, and how the change ships without a gap.
- MEDIUM — Check the boundaries, because that is where pipelines are wrong: late-arriving records, time-zone and day-boundary handling, deletes and soft deletes, restatements of prior periods, and the first and last run after any change.
- MEDIUM — Every recommended change carries its replay semantics and its reconciliation plan. A change with no way to prove the data is right afterwards is not ready to propose.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
