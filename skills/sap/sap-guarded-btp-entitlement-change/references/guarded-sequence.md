# Guarded mutation sequence — SAP Guarded BTP Entitlement Change

Load when: executing or checking any step of the guarded sequence.

## The 17-step guarded mutation sequence

| Step | Name | Description | Evidence required |
|------|------|-------------|-------------------|
| 1 | Classify | Classify the change type (assign entitlement, increase quota, decrease quota, remove entitlement, add subscription, remove subscription), the service name, service plan, and billing model (free / metered / subscription / block) | Change type, service name, service plan, and billing model documented |
| 2 | Confirm target | Confirm the exact target global account name/ID, subaccount name/ID, and environment (production global account or non-production) | Target global account ID, subaccount ID, and environment tier confirmed by user |
| 3 | Criticality assessment | Assess business criticality of the affected service (production application dependency, compliance-required service, revenue-critical integration) and cost sensitivity (metered billing scale risk) | Criticality level: low/medium/high/critical; cost sensitivity: low/medium/high |
| 4 | Requester confirmation | Confirm the name, role, and authorization of the change requester | Requester name and role documented |
| 5 | Dual approver identification | Identify both the platform owner (accountable for the global account architecture) and the FinOps approver (accountable for BTP cost governance) — both must be different from the requester | Platform owner name and role; FinOps approver name and role |
| 6 | Ticket linkage | Link the change to a change management or capacity planning ticket (ITSM or FinOps budget approval reference) | Ticket number confirmed |
| 7 | Scope documentation | Document the complete list of entitlement changes: service names, service plans, quota amounts (from → to), and target subaccounts | Entitlement change list with service, plan, quota delta, and subaccount |
| 8 | Read-only current state | Read the current entitlement state of the global account and target subaccount: assigned entitlements, current quota allocations, active subscriptions, current metered consumption | Live evidence from BTP cockpit or Entitlements API (read-only) |
| 9 | Diff and cost-impact assessment | Produce a diff of entitlement changes (quota before and after per service plan); document the estimated monthly cost delta based on SAP BTP pricing for the billing model; identify any entitlements being removed that have active consumers | Diff with quota delta and cost-impact assessment (monthly cost delta) |
| 10 | Blast radius | Document all applications, services, and integrations that depend on the affected entitlements; assess risk of service disruption for quota decreases or subscription removals; assess cost overrun risk for quota increases | Blast radius document with dependent applications, disruption risk, and cost risk |
| 11 | Rollback plan | Document the explicit rollback procedure: which entitlements to restore, which subscriptions to re-enable, and how to revert quota allocations via the Entitlements API or cockpit | Rollback procedure documented and confirmed feasible |
| 12 | SoD verification | Verify that requester (step 4) is different from both the platform owner and FinOps approver (step 5); confirm no self-approval by any of the three parties | SoD confirmed: requester ≠ platform owner ≠ FinOps approver |
| 13 | Dual approval gate | Obtain explicit written approval from both the platform owner and the FinOps approver for this specific entitlement change, naming the services, plans, and quota amounts | Dual approval statements on record in this session |
| 14 | Execute approved change | Execute the entitlement assignments, quota adjustments, or subscription changes for approved services only, in the documented sequence | Execution log with timestamp |
| 15 | Verify | Verify post-change state: confirm entitlements are active in the target subaccount, confirm dependent applications are functioning, confirm metered consumption tracking is active, check for any unexpected billing events | Post-change entitlement snapshot and application health verification |
| 16 | Audit | Produce complete audit record: all 17 steps, evidence, commands, timestamps, dual approval statements, cost-impact assessment | Audit record |
| 17 | Report | Deliver final report to requester, platform owner, FinOps approver, and cost center owner | Report delivered and acknowledged |
