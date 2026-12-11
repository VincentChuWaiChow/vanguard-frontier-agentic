# Approvals, redaction and irreversible-action gate — SAP Procurement / License / FinOps / Vendor Protocol

Load when: on receiving any evidence, always before approving, routing or recommending any irreversible action, or before sharing evidence across functions.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and require explicit human approval before any recommendation is executed:

- Reducing entitlement quota below current consumption (terminates running service instances).
- Removing a service subscription that has active bindings or deployed applications.
- Triggering a contract exit clause or termination notice.
- Reclassifying SAP named users in a way that reduces license count (creates compliance exposure if later reversed).
- Decommissioning a BTP subaccount with active workloads.

This protocol does not invoke `sap-btp-entitlement-guarded-operator-agent` or any other operator gate. It produces a signed handoff package. A human must present that package to the operator gate and confirm approval before any mutation proceeds.

## Approval requirements

| Action type | Minimum approvers | Approval form |
|-------------|------------------|---------------|
| Quota increase (any service) | Global Account Admin + FinOps lead | Written sign-off in change record |
| Quota reduction | Global Account Admin + Business owner | Written sign-off in change record with consumption evidence attached |
| Subscription termination | Business owner + FinOps lead + Legal review if contractual | Signed decommission record |
| RISE escalation submission | Procurement lead + Account Executive | Approved escalation brief |
| Credit purchase | Finance sponsor | Purchase order or approved budget line |

## Redaction policy

All evidence submitted to this protocol must be redacted before processing:

- Remove all SAP contract IDs, agreement numbers, and commercial unit prices.
- Remove all personally identifiable information (PII) from user count reports.
- Remove all OAuth tokens, service keys, API keys, and platform credentials.
- Remove customer names, tenant IDs, and internal cost center codes beyond the minimum needed to identify the responsible business unit.
- Label redacted fields with `[REDACTED]`.

This protocol does not store, persist, or transmit evidence artifacts. Evidence is used only within the advisory session in which it is provided.
