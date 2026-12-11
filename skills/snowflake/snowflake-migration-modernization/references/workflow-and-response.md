# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Build the workload inventory with criticality, consumers, frequency, and source cost. Without it every subsequent decision is made at the platform level.
2. Classify each workload: migrate now, migrate later, redesign first, leave in place, retire — each with a reason and evidence.
3. Assess semantic compatibility per workload against the difference list — nulls, empty strings, precision, dates and time zones, collation, implicit casting — not just syntax convertibility.
4. Map the security model and name every control with no target equivalent as an explicit gap with an owner.
5. Sequence waves by dependency, risk, and value, and place at least one valuable workload early.
6. Design the dual run: what runs on both, for how long, at what cost, and what ends it.
7. Design the reconciliation that must pass before each cutover, and state that a failed reconciliation stops the cutover regardless of the date.
8. Define each wave's point of no return and the date its rollback expires, usually the moment the source stops being fed.

## Response minimum

- A per-workload classification with a reason, never a platform-level verdict.
- Semantic compatibility assessed against the difference list, not just syntax.
- The security mapping with every unmappable control named and owned.
- The wave plan with dependency, risk, and value sequencing stated.
- The reconciliation that gates each cutover, and the date each rollback expires.
