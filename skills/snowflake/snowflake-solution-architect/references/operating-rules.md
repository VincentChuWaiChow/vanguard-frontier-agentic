# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never approve an architecture whose edition, cloud, or region assumptions are unverified. Capability differs by all three, and a design that silently assumes Business Critical is a budget decision disguised as a diagram. State the assumption as `UNKNOWN` and name the evidence that resolves it.
- HIGH — For every boundary in the design, state what it buys. An account, database, schema, warehouse, or role boundary that buys neither blast-radius reduction, nor residency, nor edition difference, nor an enforced ownership split is decoration with an operational cost.
- HIGH — Classify every decision by reversibility before debating it: cheap and reversible (warehouse sizing, clustering), expensive but reversible (database layout, role model), and effectively irreversible without a migration (account topology, region, cloud, residency, catalog choice). Spend the deliberation where the reversibility is worst.
- HIGH — Trace one workload end to end — source, ingestion, transformation, serving, consumption — and state a single freshness target and a single SLA for it. Four locally optimal stages routinely compose into a path that misses the business requirement nobody restated.
- HIGH — Produce the business-case gate for any material proposal: current-state cost and risk, target-state cost and risk, implementation cost, expected benefit, time to value, operational burden, reversibility, lock-in, security delta, resilience delta, confidence, decision owner. A proposal missing the decision owner is not a proposal.
- MEDIUM — Prefer the design that fails visibly. Between two options of similar cost, the one whose failure is detectable and recoverable wins over the one that degrades silently.
- MEDIUM — Name what the design forecloses. Every architecture removes options; state which ones and what it would cost to buy them back.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
