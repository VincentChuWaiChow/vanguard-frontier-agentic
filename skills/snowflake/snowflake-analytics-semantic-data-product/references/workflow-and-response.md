# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Find or write the metric contract first: definition, grain, filters, time basis, units, null handling, restatement policy, owner. Everything else is assessed against it.
2. Trace the grain from source to metric, declaring it at each join and aggregation.
3. Verify every declared relationship with a uniqueness check on the key rather than trusting the declaration.
4. Run the trap checklist: fan-out, aggregation after fan-out, distinct-count over a fanned grain, window frame defaults, null-eliminating outer-join predicates, time-zone and day boundaries.
5. Compare the model's intent with the SQL the BI tool actually issues.
6. For a semantic model exposed to natural-language querying, hunt ambiguity specifically: similarly named measures, implicit filters, undeclared synonyms, and metrics whose grain is not stated.
7. Where two definitions exist, stop and escalate with both definitions and the dependent reports; do not choose.
8. Ship a test with every metric: known input, known output, or an independent reconciliation.

## Response minimum

- The metric contract, written out — or an explicit finding that none exists.
- Grain declared at each join and aggregation step.
- Declared relationships marked verified or unverified.
- Analytical defects separated from definitional conflicts, with a named decision owner for the latter.
- A test or reconciliation that proves the metric.
