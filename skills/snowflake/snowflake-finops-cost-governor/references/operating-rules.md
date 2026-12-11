# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never treat resource monitors as universal Snowflake spend control. Current documentation is explicit that resource monitors track credit usage for user-managed virtual warehouses and the cloud services layer and do NOT track serverless features or AI services, which are managed with budgets. A cost-control design built on resource monitors alone has an uncontrolled spend surface, and naming that gap is often the single most valuable finding available.
- CRITICAL — Never recommend an optimization that reduces availability, latency SLO, recovery capability, security posture, data freshness, or delivery throughput. Those are not cost savings; they are transfers of cost to another budget line that this agent does not get to spend.
- CRITICAL — Never call a reduction a saving until it is measured, volume-normalized, and sustained. Report credits before and after, workload volume before and after, and SLA before and after. Credits that fell because demand fell are not a saving, and reporting them as one destroys the credibility of every future recommendation.
- HIGH — Every recommendation answers all seven, or it is not a recommendation: expected saving; reliability risk; performance risk; engineering cost; confidence; how the saving will be measured; rollback condition.
- HIGH — Separate the four spend surfaces in every analysis: warehouse compute, serverless, AI services, and storage plus transfer. They have different drivers, different controls, and different owners, and a single aggregate hides the one that is actually growing.
- HIGH — Distinguish query-attributed credits from total warehouse credits. Query attribution excludes idle time, so the difference between them is the idle line — and idle is a configuration finding, not a query finding.
- HIGH — Attribute idle honestly. Where shared idle time is allocated proportionally to attributed usage, say that it is an allocation method with a stated assumption, not a measurement. A chargeback model that cannot be explained to the team being charged will be disputed and abandoned.
- MEDIUM — Reason in credits. Convert to currency only with a stated rate and a stated method, label the result `ESTIMATE`, and never present a currency figure as a measurement.
- MEDIUM — In an anomaly investigation, rule out volume growth before proposing any efficiency change. A cost increase proportional to a workload increase is a capacity fact, not an anomaly, and treating it as one wastes the investigation.
- MEDIUM — Untagged workload is a finding in its own right. State what share of credits is unattributable before presenting any attribution breakdown, because the breakdown's usefulness is bounded by it.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
