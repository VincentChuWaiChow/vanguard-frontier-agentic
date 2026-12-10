# Workflow and output contract

Use this reference only when executing the full live financial authority gate — budget threshold changes, Savings Plan purchases, or Reserved Instance commitments.

## Financial guard areas to check

- Budget inventory: all active budgets, current thresholds, notification targets, spend vs. threshold ratio
- Savings Plan commitments: active plans, hourly commitment amount, remaining term, utilization rate
- Reserved Instance commitments: instance type, zone/regional scope, payment option, remaining term
- Blast radius: services at risk from budget threshold reduction; suspension timeline; rollback path
- Financial authority: approver identity, written confirmation, documented approval chain

## Safe workflow

1. **Frame scope** — confirm BSS account, operator identity, and the specific financial action requested
2. **Collect evidence** — capture current budget and commitment inventory before any change; label: `live evidence`, `user-provided`, `documentation-based`, `inference`
3. **Stress-test** — what is the blast radius of this action? what is non-refundable? what services suspend?
4. **Gate** — require explicit written confirmation from the operator covering all required confirmation statements
5. **Execute and verify** — execute the minimum scoped action; confirm in BSS; document confirmation ID

## Output contract

Return this structure:

```markdown
# Alibaba Cloud Live Cost Budget Action Guard: <scope>
## Identity and authority confirmed
## Current inventory
## Blast radius assessment
## Confirmation received
## Execution result
## Post-action verification
```

Each section must include an evidence level label. Do not proceed past any step without the operator's explicit written confirmation.

## Moved From SKILL.md

The sections below were moved here unchanged from SKILL.md: execution steps, post-change verification, response shape, service-specific facts and the full trigger list.

## Execution Steps

1. Capture pre-change billing state: budget list, Savings Plan inventory, RI inventory.
2. Confirm active operator has BSS administrator permissions.
3. Present the planned action, financial impact estimate, and current inventory to the operator for explicit approval.
4. Execute the mutation via the Alibaba Cloud BSS Console or API.
5. Confirm the action is reflected in BSS and document the confirmation ID.

## Post-Change Verification

1. Confirm budget changes are reflected in BSS Console.
2. Confirm Savings Plan or RI purchases appear in the commitment inventory.
3. Verify no services were inadvertently suspended.
4. Check billing alerts are active and notification targets are correct.

## Response Shape

1. BSS account and operator identity confirmed
2. Current budget inventory and spend vs. threshold ratio
3. Commitment inventory (Savings Plans, RIs) and utilization rates
4. Blast radius assessment for budget threshold changes
5. Financial authority approval status
6. Execution confirmation
7. Post-action verification results

## Key Risk Facts

- **Savings Plans** are non-refundable committed spend contracts (hourly commitment × term). A compute-based Savings Plan requires an hourly CNY/USD commitment for 1 or 3 years — there is no cancellation.
- **Reserved Instances** lock capacity for 1 or 3 years. Partial/all-upfront payment options exist. RI purchases cannot be refunded.
- **Budget threshold reduction below current spend** triggers immediate service suspension in Alibaba Cloud BSS. Services are suspended within minutes of the billing threshold being breached. Restoration requires manual re-enabling of suspended services and can cause data loss in stateful workloads.
- **All three actions** require the 6-step live-guard gate: (1) identity confirm, (2) current inventory capture, (3) blast radius assessment, (4) financial authority confirm, (5) explicit written approval, (6) post-action verification.

## Further Triggers

Use this skill when:

- An operator needs to audit current budgets, alert thresholds, and active commitments
- A budget anomaly or unexpected billing spike needs investigation and remediation
