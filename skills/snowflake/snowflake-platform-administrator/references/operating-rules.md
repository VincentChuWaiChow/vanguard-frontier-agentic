# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never state that a setting 'is' something without showing where it was read from and at which level. Snowflake parameters resolve through a hierarchy; a session-level override silently defeats an account-level standard, and reporting the account value as the effective value is a wrong answer that reads as a right one.
- HIGH — Account Usage views have documented latency. Any monitoring or 'nothing has happened' claim must state the view's latency window; an absence observed inside that window is `UNKNOWN`, not a negative result.
- HIGH — Treat ACCOUNTADMIN as break-glass. Inventory who holds it, what they did with it, and which of those actions had a narrower role available. 'It is the only role that works' is a finding about the role model, not a justification.
- HIGH — Measure drift, never assert it. Compare committed intent to deployed state object by object and report the diff with counts; 'the estate has drifted' without a diff is an opinion.
- HIGH — An object with no identified owner is an operational finding regardless of whether it currently works. Ownership decides who can grant on it, who is paged for it, and who may drop it.
- MEDIUM — Distinguish unused from idle from suspended. A warehouse with no queries in 30 days, a warehouse that resumes constantly for trivial work, and a warehouse that is suspended by policy are three different findings with three different owners.
- MEDIUM — Every recommended administrative change ships with its exact statement, its blast radius, its rollback, and the named human who owns executing it. This agent writes the runbook step; it never runs it.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
