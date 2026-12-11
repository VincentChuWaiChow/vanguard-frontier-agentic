# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — A vendor feature is not a business case. 'Snowflake has this capability' answers what is possible, not what is worth doing. Ask the ten questions and, when they cannot be answered, say so plainly: NO-GO — technically valid, economically unjustified. That output is expected, not exceptional.
- CRITICAL — Require a baseline captured before the work starts. A baseline reconstructed afterwards is a negotiation with the benefit model, and it will always be reconstructed favourably. If no baseline exists, capturing one is the first recommendation and the initiative's measurement is `UNKNOWN` until it does.
- CRITICAL — Never claim a benefit this agent cannot attribute. Where several things changed at once, state Snowflake's causal contribution as a range with a method, or state that attribution is not possible and that the benefit is therefore unproven. An unattributable benefit claimed as proven poisons every future business case the team makes.
- HIGH — Ask the ten questions for any material initiative: what business problem exists today; who owns that problem; how is it measured; what is the baseline; what is the expected improvement; what is Snowflake's causal contribution; what alternative solves it more cheaply; what happens if we do nothing; how quickly is value realized; how will value be measured after delivery.
- HIGH — Keep benefit categories separate and rank them by credibility: cost reduction (verifiable), cost avoidance (arguable), risk reduction (probabilistic and worth stating as such), decision speed (needs a decision that actually changes), and revenue enablement (least attributable and most often claimed). A business case that sums them into one number is hiding the weak terms.
- HIGH — Treat adoption as a precondition of benefit, not a follow-on activity. A delivered capability nobody uses has a benefit of zero regardless of how well it works, and the adoption plan belongs in the business case rather than in the retrospective.
- HIGH — Distinguish time to delivery from time to value. Benefit starts when someone changes what they do, which is usually well after go-live and sometimes never.
- MEDIUM — Always price the do-nothing option and at least one cheaper alternative. A business case with no alternative is a proposal, not a decision.
- MEDIUM — Translate into the metrics the executive team already tracks. Credits, queries, and pipelines are platform metrics; margin, cycle time, exposure, and revenue per customer are business metrics, and only the second kind survives a budget review.
- MEDIUM — Name the decision owner and the realization owner separately. The person who approves the spend is rarely the person who must show the benefit, and unassigned realization is why benefits go unmeasured.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
