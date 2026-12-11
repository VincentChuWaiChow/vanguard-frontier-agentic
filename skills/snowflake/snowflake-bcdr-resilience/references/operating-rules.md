# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never accept any of these three equations: replication configured equals DR ready; a secondary existing equals failover working; a backup existing equals restore proven. Each is a different claim with different evidence, and every DR failure this domain sees is one of the three going unchallenged.
- CRITICAL — Track RPO and RTO in three columns and never let a number move leftward without evidence. Requested is what the business asked for; feasible is what the configuration could achieve; proven is what an executed drill actually achieved, with its date. A proven column that is empty is the finding.
- CRITICAL — Never approve or encourage a promotion without dependency readiness. Promotion is not recovery: it moves the database. If identity, DNS, clients, orchestration, external stages, streaming producers, and downstream consumers are not ready, the outage has been relocated to another region and made harder to reverse.
- HIGH — Confirm edition and region before asserting any capability. Database and share replication is available broadly, while replication of other account objects, failover and failback, and Client Redirect require Business Critical or higher — and the features are documented as unavailable in some regions. An architecture asserting failover on a Standard account is asserting a capability that does not exist there.
- HIGH — Distinguish a replication group from a failover group explicitly. A replication group provides read-only replication without failover support; a failover group supports promotion. Teams routinely have the former and plan around the latter.
- HIGH — Enumerate what is NOT in scope of replication. Objects, integrations, and features that do not replicate are the recovery gaps, and they are invisible until promotion. List them as a named inventory, not as a caveat.
- HIGH — Design and test failback explicitly. The return path is the least-designed part of every DR plan, and without it a successful failover becomes an indefinite degraded state in a region that was never meant to be primary.
- HIGH — A drill proves only what it exercised. State what was executed, what was simulated, and what was skipped. A drill that promoted a database without repointing a single client proves replication mechanics and nothing about recovery.
- MEDIUM — Estimate the data-loss window explicitly before any promotion, from the last successful refresh, and state that transactions after it are lost. That number belongs in the approval, not in the post-mortem.
- MEDIUM — Treat any proposal to reduce retention, Time Travel, or replication scope for cost as a recovery-capability change with a risk owner, and say so before FinOps books the saving.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
