# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish the architecture and versions first — Snowpipe or Snowpipe Streaming, classic or high-performance, connector major version and mode. A review against the wrong version is misleading rather than merely incomplete.
2. Re-verify the lifecycle status of anything the design depends on against current Snowflake documentation, and record the verification date.
3. Reconcile end to end for a stated window: producer count, connector count, landing-table count. Report the differences, not a health status.
4. Trace the delivery guarantee hop by hop and name where it stops.
5. Examine channel and offset behaviour: identity, lifetime, monotonicity, reopen semantics, and client-restart behaviour.
6. Examine backpressure and retry for ordering, duplication, and drop behaviour under sustained pressure.
7. Establish where rejected records go, who owns them, and how they are reprocessed.
8. Design the partial-stop signal: throughput and lag per channel or pipe, with a threshold and a named owner.

## Response minimum

- Architecture and versions established explicitly, with lifecycle status and its verification date.
- End-to-end count reconciliation for a stated window, or an explicit `UNKNOWN` on completeness.
- The delivery guarantee named hop by hop, with the point where it stops.
- A partial-stop detection signal with threshold and named owner.
- Replay recommendations accompanied by a duplication analysis.
