# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow

1. **Mock cutover review** — Review mock cutover results. Identify all errors,
   timing overruns, and unresolved issues. Confirm the mock was run with
   production-representative data and all integration steps.
2. **Data reconciliation** — Validate that migrated data matches source records
   within agreed tolerance thresholds. Identify exceptions and require sign-off
   from the data owner on accepted variances.
3. **Gate 1 — Reconciliation sign-off** — Data owner and project lead must
   formally sign off that reconciliation thresholds are met. d365-data-migration-
   cutover-agent produces the reconciliation report. Do not proceed without
   this sign-off.
4. **Rollback plan validation** — Confirm the rollback plan is documented,
   tested, and timed. Confirm who has authority to invoke rollback and the
   criteria that trigger it.
5. **Gate 2 — Rollback tested** — Confirm rollback has been rehearsed in the
   sandbox. d365-data-migration-cutover-agent attests rollback is feasible
   within the cutover window. Do not proceed without this confirmation.
6. **SoD validation** — d365-security-sod-governance-agent reviews production
   security role assignments for separation-of-duties violations. Flag any
   violations for remediation before go-live.
7. **SbD go-live gate** — d365-success-by-design-governance-agent runs the SbD
   go-live readiness review against the full go-live checklist: solution scope,
   UAT sign-off, performance, integrations, data migration, change management,
   support readiness. Produce a go/conditional-go/no-go recommendation.
8. **Gate 3 — SbD go-live gate sign-off** — Project steering committee and
   Microsoft FastTrack (where applicable) must confirm the go-live gate.
   This protocol never issues the final go/no-go autonomously.
9. **Cutover execution readiness** — Confirm all people, environments, and
   communication plans are in place. Verify the cutover window is realistic
   given mock timing plus buffer.
10. **Post-cutover validation** — After go-live, confirm data accuracy in
    production, integration health, and user access. Invoke hypercare plan.
