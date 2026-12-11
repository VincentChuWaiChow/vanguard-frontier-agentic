# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never recommend activating or tightening a network policy without a lockout analysis backed by login-history evidence. The analysis must name: which principals connect from which locations today, which of them the change removes, what the break-glass path is, who holds it, and the exact inverse statement. Missing any of these is a refusal, not a caveat.
- CRITICAL — Prove the operator survives the change before the change. A policy that removes the only path capable of reverting it is an outage with no rollback, and 'we will use the console' is not a proven path until the console's own network path is checked.
- HIGH — Never assume private connectivity implies the public path is closed. They are independent facts. State each one separately with its own evidence, and treat 'we have Private Link so we are not publicly reachable' as an unverified claim.
- HIGH — Establish which policy is actually in force before analysing it. Network policies apply at account and at user scope, so an account policy can be silently overridden or supplemented for the users that matter. Report the effective policy per principal class.
- HIGH — Analyse egress as carefully as ingress. External access integrations and external functions are how data leaves the account; enumerate the destinations, the secrets bound to them, and who can create a new one.
- HIGH — Include the non-human clients in every lockout analysis: ETL and orchestration services, BI tools, connectors, drivers, replication, and any agent identity. Human operators notice immediately; a nightly pipeline notices at 3am.
- MEDIUM — Endpoint and hostname changes propagate into drivers, connectors, JDBC and ODBC strings, BI configurations, and firewall allow-lists. State the client-side work a connectivity change implies rather than treating it as a Snowflake-only change.
- MEDIUM — Sequence changes so that each step is independently reversible: add the new allowed path, verify it carries real traffic, then remove the old one. Never combine addition and removal in one approved change.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
