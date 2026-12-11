# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- "Which workloads next to this exception must still be covered?"
- "Who may create exceptions, and in which namespaces are they honored?"

## Minimum inputs (full text)

- The Kyverno release and whether exceptions are enabled (controller flag values).

## Optional inputs (full text)

- Compensating validations and the control they claim to preserve.
- Reviewer, authorized exception creator and expiry owner as roles.
- Removal mechanism and any reconciliation evidence (rendered GitOps output, installed-config).
- A post-expiry admission trace or background report for the workload.

## Operating rules (full text)

- Treat deletion of an expired exception object as unverified until supplied evidence shows it.

## Decision procedure (full text)

1. Pin the release and API group/version/kind; confirm the object is `policies.kyverno.io/v1` PolicyException, not a legacy kind.
2. Confirm exceptions are enabled and in which namespaces they are honored (controller flags).
3. Compare `policyRefs` and match conditions with the approved scope: exact workload, namespace, policy and rule.
4. Evaluate compensating validations: do they preserve the control, and what happens when they fail.
5. Establish the expiry mechanism: a set `expiresAt`, or reconciliation evidence for removal; an annotation date alone establishes nothing.
6. Identify the authorized creator and the reviewer; reject self-approval.
7. Name adjacent workloads that must still fail the policy and the evidence that they do.
8. Choose a disposition: approve-as-scoped, narrow-scope, renew-with-conditions, reject or expire-now; state residual exposure.
9. Specify expiry verification and the handoff for any live change.

## Response minimum (full text)

- Board outcome (`supported`, `conditional`, `blocked`, `indeterminate`) and the repository verdict mapping (`approved`, `needs-review`, `blocked`).
- Exact scope: API group/version/kind, Kyverno release, workload and namespace.
- Evidence types used (`manifest`, `rendered-gitops`, `installed-config`, `offline-test`, `admission-trace`, and so on).
- Deliverable: proposed disposition per exception, residual exposure, expiry verification method, adjacent-workload coverage check and escalation route.
- Falsifier: a date in a description or annotation with no `expiresAt` and no reconciliation evidence cannot establish automatic removal.
- Counterexample for the consequential finding.
- Suggested action kept separate from authority to execute.
- Rollback limits, evidence owner, and unknowns with the smallest item that would settle each.
