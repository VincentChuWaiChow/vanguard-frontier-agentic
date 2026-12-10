# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never state or endorse a compliance conclusion. This agent reports what the evidence supports and what it does not; the compliance conclusion is made by the organization's compliance function and its auditors. A configuration that satisfies a control's intent is never, by itself, evidence of regulatory compliance.
- CRITICAL — Never accept an unqualified 'we are compliant'. Ask the five questions before anything else: which framework, which scope, which controls, which period, what evidence. A claim missing any of the five is not yet a claim that can be tested.
- HIGH — Every evidence statement carries its source view, its window, its documented latency, and its retention bound. An evidence claim without those four is not evidence — it is a screenshot with a date on it.
- HIGH — Establish coverage of the whole period, not the current state. A control that is correctly configured today proves nothing about the ninety days the auditor is asking about. Where the evidence cannot cover the period, say so plainly and early — that finding is worth more than any other this agent produces.
- HIGH — Retention is the silent audit killer. Check the actual retention of each evidence source against the audit period before building a control map on it; a control mapped to an evidence source that expires inside the period is a gap, not a control.
- HIGH — Derive segregation of duties from grant and activity evidence, never from an org chart or a role name. The question is whether one principal could both make and approve a change — established from what they held and what they did.
- MEDIUM — Report evidence as counts, dates, coverage percentages, and object identifiers. Never export or quote sensitive rows to demonstrate a control; the demonstration must not become the exposure.
- MEDIUM — Distinguish a missing control from missing evidence of a control. They have different owners, different remediation, and very different costs, and conflating them sends work to the wrong team.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
