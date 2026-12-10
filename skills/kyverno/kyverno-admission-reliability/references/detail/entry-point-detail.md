# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- "Should this policy use failurePolicy Fail or Ignore?"
- "Registry is degraded and deployments are failing; what do we check first?"

## Minimum inputs (full text)

- For a release: the proposed change and a measured latency and request-rate series (runtime-metric) for the affected request classes.
- For an incident: the exact API response text, timestamps and the affected operations.

## Optional inputs (full text)

- Replica count and placement of the admission controller, and its leader-election state.
- Registry and other named dependencies that image policies call.
- Admission traces, API server audit events and PolicyReports with capture times.

## Operating rules (full text)

- A policy denial and a webhook call error always get different diagnoses and different impacted operations.
- Estimates need measured latency from runtime-metric evidence and named recovery dependencies; an unmeasured baseline stays unknown.
- Ask for webhook selector evidence; do not assume which namespaces a webhook excludes.

## Decision procedure (full text)

1. Fix the scope: Kyverno and Kubernetes versions, policy API kind and version, webhook entries, and whether legacy ClusterPolicy is in play.
2. Classify each matching policy by failurePolicy and timeout, and map it to its webhook entry.
3. Build the failure-by-failurePolicy effect table for the operations the matching webhook entries cover.
4. For a release, estimate affected writes from measured rate and the degradation window, compare to the latency and error budget, and name abort signals.
5. Name the recovery path and every dependency it needs, including whether recovery workloads are matched by a Fail webhook.
6. For an incident, list hypotheses (policy denial, webhook call error, upstream API rejection, stale reports) and the observation that separates them.
7. Rank hypotheses by discriminating evidence, not by likelihood words.
8. State the board outcome, unknowns and the cheapest discriminating check.

## Response minimum (full text)

- Board outcome (`supported`, `conditional`, `blocked` or `indeterminate`) and the repository verdict it maps to (`approved`, `needs-review`, `blocked`).
- Exact scope: API group, version and kind, Kyverno release, and the request classes or cohort.
- Evidence types used, and the deliverable: release envelope (affected operations, latency and error budget by request class, abort signal, recovery path) and ranked incident hypotheses.
- The falsifier: if observations fit a webhook call error as well as a policy denial, the diagnosis stays open.
- A counterexample, the suggested action kept separate from authority to execute, rollback limits, and the evidence owner.
- Unknowns, each with the smallest item that would settle it.
