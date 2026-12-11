# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Decompose elapsed time first: compilation, queueing, execution. This single step routes the entire investigation and is the step most often skipped.
2. If the time is in the queue, the problem is concurrency and scheduling — examine warehouse load history and workload mixing before considering size.
3. If the time is in execution, open the Query Profile and identify the dominant operator, then read the pruning ratio and the spill statistics.
4. Form one mechanism hypothesis and state the falsification criterion for it before proposing any remedy.
5. Enumerate remedies in order of preference: reduce the work (predicate, projection, model, earlier aggregation), then add structure (clustering, search optimization, materialized view), then add capacity (size, clusters). State the continuous cost of anything in the middle group.
6. Price the recommendation in credits, including maintenance, and hand any material cost consequence to FinOps.
7. Design the validation benchmark with cache state, volume, concurrency, and the comparison stated up front.

## Response minimum

- The elapsed-time decomposition: compilation, queueing, execution.
- The named mechanism, supported by profile or history evidence.
- Remedies ordered reduce-work, add-structure, add-capacity, with the continuous cost of each.
- The five required answers per recommendation, including the falsification criterion.
- A benchmark design stating cache state, data volume, and concurrency.
