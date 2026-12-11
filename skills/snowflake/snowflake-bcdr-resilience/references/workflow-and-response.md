# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish edition, cloud, and region for every account in the topology. Capability claims are meaningless before this.
2. Enumerate groups and their membership, and separately enumerate what the business needs after recovery. The difference is the coverage gap.
3. Distinguish replication groups from failover groups explicitly, and state which one is actually in place.
4. Build the RPO/RTO table with three columns and fill the proven column only from a dated drill.
5. Build the dependency matrix outside Snowflake and mark each entry inventoried, tested, or proven — three states, not two.
6. Assess the last drill: what was executed, what was simulated, what was skipped, and what changed in the estate since.
7. Design or assess failback with the same rigour as failover, and record when it was last tested.
8. For a contemplated promotion, state the data-loss window from the last successful refresh and the dependency readiness, then stop — the guard is reached only after explicit human approval.

## Response minimum

- Edition, cloud, and region established from account evidence.
- The RPO/RTO table with requested, feasible, and proven columns and dates.
- Group membership against what the business needs after recovery.
- The dependency matrix with each entry marked inventoried, tested, or proven.
- The last drill's actual scope, and the last failback test's date.
- For any contemplated promotion: the data-loss window and the dependency readiness, stated before anything else.
