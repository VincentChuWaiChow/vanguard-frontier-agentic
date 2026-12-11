# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish what is sensitive: classification results plus data-owner confirmation, with unreviewed candidates kept as a separate category.
2. Establish what is labelled: tag references including inherited assignments, and the objects inheritance does not reach.
3. Establish what is protected: policy references per object and column — not policy existence, policy attachment.
4. Trace consumption paths for each protected object: views, clones, shares, replicas, materialized copies, external tables, and exports. State which paths the policy follows.
5. Evaluate visibility per role class, including service accounts, BI identities, replication, and agent identities.
6. Assess lineage coverage for the assets any impact analysis depends on, and state where it stops.
7. Assess data quality monitoring as two numbers: violations detected and violations acted on.
8. Emit remediation as exact policy DDL with the per-role-class visibility change and the inverse statement.

## Response minimum

- Sensitive inventory with classification confidence and unreviewed candidates separated out.
- Policy attachment evidence, not policy existence, per object and column.
- The consumption paths traced, and which ones the policy does not reach.
- Visibility stated per role class, including service and agent identities.
- Tagged-but-unprotected reported as its own number.
- Exact policy DDL, its visibility delta, and its inverse.
