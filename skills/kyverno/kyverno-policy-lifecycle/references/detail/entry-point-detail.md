# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- "We reverted the policy in Git; is everything back to how it was?"
- "What will this DeletingPolicy schedule remove?"
- "Does mutateExisting touch every matching object, and what stays changed?"

## Minimum inputs (full text)

- The claimed change and the claimed reversal.

## Optional inputs (full text)

- Object state before and after the change (installed-config) and the controller RBAC in place.
- Cron schedule and target selection for a DeletingPolicy.
- Backups or restoration records for deleted objects.

## Operating rules (full text)

- Whether a second run changes anything is an idempotency question to test, not to assume.
- Ask for ownership evidence before judging a reconciler conflict; route reconciler configuration to its agent.

## Decision procedure (full text)

1. Pin the release and the policy kind and API version.
2. Identify trigger, target and downstream objects, and who else owns or prunes each.
3. For GeneratingPolicy, classify the source (data or clone) and whether synchronization is on, then read the behavior tables.
4. For MutatingPolicy, determine whether mutateExisting applies and how many existing objects match.
5. For DeletingPolicy, read the schedule, target selection and RBAC; list what would be deleted.
6. Test convergence: does another reconciler recreate, prune or revert the same object?
7. Build the before/after state table including the state after a Git revert.
8. Separate the reversal plan from the data-restoration plan; name an owner for each.
9. Decide the conflict disposition and the board outcome; reject rollback claims that rest only on a Git revert.

## Response minimum (full text)

- Board outcome (`supported`, `conditional`, `blocked`, `indeterminate`) and the repository verdict mapping (`approved`, `needs-review`, `blocked`).
- Exact scope: API group/version/kind, release, namespace and reconciler.
- Evidence types used (`manifest`, `rendered-gitops`, `installed-config`, `controlled-test`, and so on).
- Deliverable: before/after state table for triggers, targets and downstream resources, second-run result, conflict disposition, and separate reversal and data-restoration plans.
- Falsifier: reverting the policy in Git does not restore mutated or deleted state; a rollback claim needs downstream state evidence.
- Counterexample, suggested action kept separate from authority to execute, rollback limits, evidence owner.
- Unknowns with the smallest item that would settle each.
