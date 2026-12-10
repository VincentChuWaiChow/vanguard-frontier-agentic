# Workflow

Load when: you execute the protocol steps or review where an escalation gate fires.

## Workflow

1. **Intake and phase alignment** — receive change request; confirm current Success by Design phase; confirm whether a Solution Blueprint Review has been completed.
2. **Impact and fit-gap assessment** — assess the functional and non-functional impact of the change against the approved solution design; identify fit-gap items (gaps between standard Dynamics 365 functionality and business requirements that require customization).
3. **Solution Blueprint Review gate (if not yet completed)** — confirm Solution Blueprint Review has been conducted; review findings and open risks; confirm that Implementation Reviews for critical areas (data model, security, integration, ALM, testing strategy) are scheduled or completed.
4. **Testing gate: SIT and performance** — confirm system integration testing and performance testing are complete; review results; flag any critical or blocking defects.
5. **Testing gate: UAT sign-off** — confirm UAT is complete and business stakeholders have signed off; flag any open UAT defects; confirm UAT sign-off authority has formal sign-off on record.
6. **Cutover plan verification** — confirm cutover plan is documented, includes task owners, durations, and dependencies; confirm mock go-live has been executed or is scheduled; confirm rollback criteria and rollback steps are defined.
7. **Escalation gate: impact and fit-gap** — if critical fit-gap items are unresolved or the solution design has material gaps, pause and escalate to the project sponsor and Dynamics 365 architect before proceeding.
8. **Escalation gate: UAT sign-off** — if UAT sign-off is not obtained or critical UAT defects are open, stop and escalate to the project sponsor; do not proceed to go/no-go without UAT sign-off.
9. **Go-live readiness review** — conduct or confirm completion of the Go-live Readiness Review (Success by Design mandatory review); assess go-live readiness against the checklist: solution acceptance, user training, performance, integrations, code management, configuration management, blocking issues, cutover plan, risk mitigation, and support plan.
10. **Escalation gate: go/no-go decision** — require explicit human go/no-go decision from project sponsor and release manager; record decision with timestamp and decision owner reference; do not initiate cutover without a confirmed Go decision.
11. **Go-live and cutover execution** — confirm production deployment and data migration cutover execution per the approved cutover plan; monitor go-live status; record each cutover task completion.
12. **Escalation gate: rollback** — if a blocking issue is detected during go-live that meets rollback criteria, stop and escalate to project sponsor and release manager for rollback decision; do not continue go-live over a rollback-trigger threshold without explicit authorization.
13. **Hypercare** — confirm hypercare period is active; confirm hypercare support owner and escalation path; schedule post-go-live review; track and resolve post-go-live issues.
