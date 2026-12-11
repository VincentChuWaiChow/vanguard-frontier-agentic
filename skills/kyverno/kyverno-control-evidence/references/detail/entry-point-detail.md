# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- "How many requests did the policy block, and does that go in the coverage number?"
- "Which business measures can the pilot report?"

## Minimum inputs (full text)

- A caller-supplied as_of time and window; this skill does not invent freshness thresholds.

## Optional inputs (full text)

- Exception lists with scope and expiry, and the per-result breakdown (pass, fail, warn, error, skip).
- Retention settings of reports, metrics and events.
- Owners and baselines for any business measure.

## Operating rules (full text)

- Blocked requests never enter an object denominator; a denied create never became an object.
- Savings or incident-prevention claims need an attributable comparison; without one they are not made.

## Decision procedure (full text)

1. Define the population: inventory, scope rule, capture time and who owns it.
2. Fix the as_of time and window supplied by the caller; refuse to infer them.
3. Classify each in-scope object by evidence: fresh result (any of pass, fail, warn, error or skip), stale result, excluded, excepted (skip results, checked against expiresAt and as_of), or no result.
4. Compute numerator and denominator from stated items only and record evidence lineage for each number.
5. Separate request-event evidence (blocked creates, request_allowed counters) from object evidence and keep the denominators apart.
6. List blind spots with their cause named or marked unknown.
7. List the claims the evidence cannot support, such as an estate-wide percentage.
8. For business measures, attach an owner, unit, window and counter-metric, and mark baselines unknown until measured.

## Response minimum (full text)

- Board outcome (`supported`, `conditional`, `blocked` or `indeterminate`) and the repository verdict it maps to (`approved`, `needs-review`, `blocked`).
- Exact scope: API group, version and kind, Kyverno release, and the cohort or namespace set.
- Evidence types used, and the deliverable: numerator, denominator, time window, blind spots and evidence lineage for each claim, plus the claims the evidence cannot support.
- The falsifier: a green report with an unknown population cannot support an estate-wide assertion.
- A counterexample, the suggested action kept separate from authority to execute, rollback limits, and the evidence owner.
- Unknowns, each with the smallest item that would settle it.
