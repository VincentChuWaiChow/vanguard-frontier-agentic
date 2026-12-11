# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- "What is the abort criterion and rollback path for this cohort?"
- "Can we move this control to native ValidatingAdmissionPolicy?"

## Minimum inputs (full text)

- A parity result on a shared corpus, with the operations covered (CREATE, UPDATE, DELETE) and the CLI version.

## Optional inputs (full text)

- Real old/new object pairs for UPDATE-sensitive controls (controlled-test or admission-trace).
- Exceptions per cohort, owners, canary window results and the environment's upgrade documentation.

## Operating rules (full text)

- Offline UPDATE parity is not evidence for UPDATE-sensitive controls.
- Rollback claims that depend on legacy engine behavior stay unverified until the environment's upgrade documentation is supplied.

## Decision procedure (full text)

1. Pin source and target releases; check whether legacy kinds are present and must be re-expressed.
2. Define cohorts and the required controls per cohort.
3. Inventory the shared parity corpus and mark CREATE, UPDATE and DELETE coverage.
4. Diff results per operation; explain every difference or block the cohort.
5. For UPDATE-sensitive controls, require real old/new pairs; otherwise mark parity unproven.
6. Fold in exceptions per cohort and confirm expiry and scope.
7. Define the Audit canary window, the Deny promotion criteria and the abort criterion per cohort.
8. State the rollback constraint, including state that a policy revert does not undo.
9. Order cohorts, assign owners and decide the board outcome per cohort.

## Response minimum (full text)

- Board outcome (`supported`, `conditional`, `blocked`, `indeterminate`) and the repository verdict mapping (`approved`, `needs-review`, `blocked`), per cohort.
- Exact scope: source and target releases, API group/version/kind, cohort definitions.
- Evidence types used (`manifest`, `offline-test`, `controlled-test`, `admission-trace`, and so on).
- Deliverable: cohort decision matrix, parity diff on a shared corpus with CREATE, UPDATE and DELETE coverage, abort criteria and the rollback constraint for each cohort.
- Falsifier: one unexplained allow/deny difference on a required control blocks that cohort, because it is the demonstrated parity defect and the cohort cannot move.
- Counterexample, suggested action kept separate from authority to execute, rollback limits, evidence owner.
- Unknowns with the smallest item that would settle each.
