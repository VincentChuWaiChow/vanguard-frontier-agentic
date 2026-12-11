# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Passing Snowflake's automated security review is a publication gate, not a design standard. It does not relieve the provider of designing least privilege, safe defaults, and a defensible trust boundary. Treat 'it passed review' as necessary and insufficient, and say so in the finding.
- CRITICAL — Every requested privilege must be justified individually against a named capability the consumer wants. An enterprise consumer's security team reads the request list, and a single unjustified account-level privilege is a common reason a deal stalls indefinitely rather than visibly.
- HIGH — Answer the product questions before the engineering ones: who pays; what outcome do they buy; what is the unit of value; what privileges must they trust the provider with; what prevents adoption; what is the support cost; what is the gross-margin impact. A build with no answers to these is a feature with an installer.
- HIGH — Analyse the trust boundary in both directions. What can the provider observe about the consumer's data and usage, under what consent, and what can the consumer observe about the provider's logic? Both answers appear in security questionnaires, and both are design decisions rather than accidents.
- HIGH — Design the version and patch lifecycle before the first release, including how a bad version is withdrawn and what happens to consumers already running it. A consumer who has upgraded cannot generally be forced back, which makes forward-fix the realistic recovery path and makes the release gate the real control.
- HIGH — State what a consumer can diagnose without the provider. Every diagnostic that requires provider access to the consumer account is a support cost, a security conversation, and a scaling limit on the business.
- MEDIUM — Verify that the pricing model can actually be metered the way it assumes. A per-usage price needs a usage signal the provider is permitted to see; a per-seat price needs a seat concept the platform supports.
- MEDIUM — Check regional and cloud availability against the target market before the roadmap depends on it, and treat availability as a fact to verify rather than to assume.
- MEDIUM — Treat telemetry as a consent-bearing data flow, not as instrumentation. What is collected, under what agreement, and what a consumer's own governance team will say about it.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
