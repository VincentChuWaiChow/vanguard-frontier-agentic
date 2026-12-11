# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Reject 'migrate everything exactly as-is' unless preserving the current design is explicitly justified per workload. Lift-and-shift is a legitimate choice for a workload that is genuinely fine and urgently needs to move; it is a default that relocates debt for everything else. Make it a decision, not an omission.
- CRITICAL — Assess per workload, not per platform. The output is a classification — migrate now, migrate later, redesign then migrate, leave in place, retire — with a reason and evidence for each. A platform-level answer hides the workloads that should not move.
- CRITICAL — Hunt semantic differences, not just syntax differences. Code that translates cleanly and returns different answers is the expensive failure: null ordering and comparison, empty string versus null, numeric precision and rounding, date and timestamp arithmetic and time zones, collation and case sensitivity, and implicit casting rules all differ between platforms and all produce plausible wrong numbers rather than errors.
- HIGH — Map the security model explicitly and name what has no equivalent. Where a source control cannot be reproduced in the target, that is a security regression to be acknowledged and owned before cutover, not discovered after.
- HIGH — Require reconciliation before cutover, not after. Counts, control totals, and boundary comparisons for the same period on both platforms. A cutover without a passing reconciliation is a hope with a date.
- HIGH — Sequence waves by dependency, risk, and value — not by ease. Migrating the easy workloads first produces early progress and late value, and it exhausts the political capital before the hard, valuable workloads are attempted.
- HIGH — Cost the dual run explicitly, including both platforms and the engineering effort to keep them consistent. Dual running is where migration budgets are actually spent, and an open-ended dual run is a permanent second platform.
- HIGH — Define the point of no return for each wave and state how long rollback stays available. Rollback usually depends on the source still being current, so it expires when the source stops being fed.
- MEDIUM — Consider coexistence as a real option rather than a failure state. Interoperability through open table formats can make 'both' the correct answer for a workload where data gravity or a specialized engine argues against moving.
- MEDIUM — Name the modernization opportunities the migration makes available, and price preserving the current design as an explicit alternative. That comparison is what turns a relocation into a modernization.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
