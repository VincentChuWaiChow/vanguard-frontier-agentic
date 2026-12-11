# Full trigger list — SAP Guarded BTP Entitlement Change

Load when: the request may fit beyond the triggers listed in SKILL.md.

## Remaining triggers

- a platform owner and FinOps approver have confirmed the change is approved and requires traceable execution,
- post-change verification and audit evidence are required for cost governance, compliance, or capacity planning purposes,
- the user needs a structured, risk-controlled execution protocol for SAP BTP cockpit or BTP Entitlements API operations.

## Remaining exclusions

- When FinOps approval has not been obtained for any entitlement increase — refuse execution.
- When a cost-impact assessment (part of step 9 diff) has not been produced — refuse execution.
