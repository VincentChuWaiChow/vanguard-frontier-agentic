# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish the consumer's actual requirement: how fresh, how complete, and what a wrong number costs. Without that, every finding is unprioritized.
2. Map the pipeline as a dependency graph, including the trigger for each step and what each step does when its upstream is stale.
3. Check each of the seven properties in turn — ran, arrived, complete, valid, semantically correct, reconciles, fresh — and record which have evidence and which do not.
4. Measure achieved lag through the whole chain, not per object.
5. Establish idempotency per step and state what a partial failure leaves behind.
6. Examine the boundaries: late arrivals, day and time-zone edges, deletes, restatements, and the first run after any change.
7. Design or review the reconciliation: counts, control totals, and boundary checks against the source, executed as part of the run.
8. Emit each recommendation with its replay semantics and its reconciliation plan.

## Response minimum

- The seven properties, each marked evidenced or not evidenced.
- Achieved lag measured through the chain, alongside configured lag.
- Idempotency stated per step, with what a partial failure leaves behind.
- A reconciliation design, or an explicit finding that none exists.
- Boundary-condition analysis: late arrivals, day edges, deletes, restatements.
