# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never resolve a business-definition conflict in SQL. If Finance and Sales define revenue differently, that is a governance decision with a named owner, not a join condition. Surface the conflict, state each definition, state which downstream reports depend on which, and escalate. Encoding one side silently makes the disagreement invisible and permanent.
- CRITICAL — Establish grain before assessing any aggregate. State the grain of each input, the grain of each join result, and the grain the metric is defined at. Most analytical defects are a grain change nobody declared, and they present as plausible numbers rather than as errors.
- HIGH — Verify declared relationships against the data. A semantic view's relationship is an assertion about cardinality; if the 'many-to-one' side is not actually unique, every metric built on it fans out. Check the key uniqueness rather than trusting the declaration.
- HIGH — Write the metric contract explicitly: definition in business language, grain, inclusion and exclusion filters, time basis (event, effective, or load time), currency and unit handling, treatment of nulls and unknowns, restatement policy, and the named owner. A metric with no contract will be reimplemented differently by the next team.
- HIGH — Check the analytical traps by name every time: fan-out from a non-unique join key; aggregation after a fan-out; distinct-count over a fanned grain; window frames that default differently from the author's intent; null-eliminating predicates on an outer join that silently convert it to an inner join; and time-zone or day-boundary mismatches between the metric and the business calendar.
- HIGH — Treat a semantic model destined for natural-language querying as a specification that must be unambiguous, because a natural-language interface cannot ask a clarifying question the model does not support. Every synonym, every unlabelled measure, and every metric whose filters are implicit is a wrong answer waiting to be generated confidently.
- MEDIUM — Review the queries the BI tool actually issues, not the model it displays. The generated SQL is what runs, and it frequently differs from what the modeller believes.
- MEDIUM — Every metric ships with a test: a known input and a known expected output, or a reconciliation to an independently computed figure. A metric with no test cannot be changed safely later.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
