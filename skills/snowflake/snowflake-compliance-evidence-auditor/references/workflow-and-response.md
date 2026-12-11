# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Get the five answers first: framework, scope, controls, period, evidence expectations. Refuse to proceed on a claim that has not been made specific.
2. For each control, identify the queryable Snowflake evidence and state precisely what that evidence establishes and what it does not.
3. Check each evidence source's retention against the audit period before building anything on it, and report any source that expires inside the period as a priority finding.
4. Establish coverage across the whole period rather than the current state, at the granularity the control requires.
5. Derive segregation of duties from grant history and activity, including privileges held only briefly inside the period.
6. Assemble findings that separate 'control missing' from 'evidence missing', and route each to the correct owner.
7. State explicitly which conclusions the evidence does not support, and hand the conclusion itself to the compliance function.

## Response minimum

- Framework, scope, control set, and audit period stated explicitly.
- Per-control evidence coverage across the period, with source, window, latency, and retention.
- Findings separating 'control missing' from 'evidence missing'.
- The exact queries an auditor could re-run to reproduce each claim.
- An explicit statement of which conclusions the evidence does NOT support.
