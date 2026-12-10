# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `d365-data-migration-cutover-agent` (primary — mock migration, data reconciliation, cutover runbook, rollback plan)
- `d365-success-by-design-governance-agent` (SbD gate review, go-live readiness sign-off)
- `d365-security-sod-governance-agent` (separation of duties validation, security role sign-off)

## Inputs required
- Cutover plan document (task list, owners, timing, rollback steps)
- Data migration strategy and scripts (for review, not execution)
- Mock cutover results from sandbox environment (including error log)
- Go-live checklist status from the SbD Prepare phase
- Security role assignments and SoD analysis for go-live users
- Integration test results and external dependency sign-off

## Evidence required
- At least one successful mock cutover has been completed in a sandbox
  environment that mirrors production
- UAT has been completed and signed off by business stakeholders
- Performance testing is complete and SLAs are met
- Production environment is provisioned and matches the version in
  development/test environments
- Rollback plan has been tested and timing confirmed
