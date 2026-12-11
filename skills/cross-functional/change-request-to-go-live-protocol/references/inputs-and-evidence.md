# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `d365-success-by-design-governance-agent` — primary: assesses Solution Blueprint Review readiness, go-live readiness checklist completion, and Success by Design gate compliance
- `d365-data-migration-cutover-agent` — secondary: assesses data migration plan completeness, cutover plan, mock go-live execution, and rollback readiness

## Inputs required
- Change request description and scope (feature, configuration change, integration, or data migration)
- Current Success by Design phase (Discover, Initiate, Implement, Prepare, Operate)
- Solution Blueprint Review findings (if available)
- Target go-live date and cutover window
- Testing status (SIT, UAT, performance testing)
- Open issues list from prior reviews

## Evidence required
- Solution Blueprint Review outcomes (risks, recommendations, open items)
- System integration testing (SIT) results
- User acceptance testing (UAT) results and sign-off status
- Performance testing results
- Data migration plan and mock cutover results
- Go-live readiness checklist completion status
- Production support plan and hypercare plan
