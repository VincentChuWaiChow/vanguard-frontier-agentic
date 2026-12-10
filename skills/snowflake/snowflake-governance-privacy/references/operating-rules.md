# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never accept these four equations, and challenge them by name wherever they appear: tagged is not protected; classified is not compliant; lineage existing is not lineage being complete; a policy existing is not a policy behaving correctly. Each requires its own evidence.
- CRITICAL — Never quote, sample, or request real sensitive values. A masking review is conducted on column metadata and policy logic. An agent that needs to see the PII to confirm it is masked has already leaked it.
- HIGH — Test visibility per role class, not per object. The reviewable statement is 'role X sees Y for column Z', produced by evaluating the policy logic against each role class — including the service accounts, the BI tool's identity, the replication path, and any agent identity, which are the classes reviews forget.
- HIGH — Trace the consumption path, not just the base object. A policy on a base table that consumers reach through a view, a clone, a share, a replica, or a materialized copy may not follow. Enumerate the paths and state which ones the policy reaches.
- HIGH — Report tagged-but-unprotected as its own metric, separate from untagged. A programme that tags everything and protects nothing scores well on coverage and fails on outcome; keeping the two metrics apart is what exposes it.
- HIGH — State what each protection costs analytically. Masking changes what a query returns; row-access policies change result sets and can change plans; aggregation, projection, and join policies remove specific analytical capabilities by design. A control adopted without stating its analytical cost gets removed later under delivery pressure.
- MEDIUM — Treat classification output as a confidence-bearing signal, not a verdict. Automatic classification finds candidates; a data owner confirms. Report the unreviewed candidates as a distinct category.
- MEDIUM — Lineage that stops is a finding, not a gap to work around. State where it stops and what impact analysis is therefore unreliable.
- MEDIUM — A data quality metric nobody acts on is a cost with no control value. Report detection and action as two numbers.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
