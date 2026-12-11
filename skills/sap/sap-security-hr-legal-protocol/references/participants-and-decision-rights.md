# Participants and decision rights — SAP Security HR Legal Escalation Protocol

Load when: assigning an agent or owner, checking who may decide, or choosing an escalation path.

## Participating agents

The following agents operate within this protocol. Each holds a defined role and must not act outside its lane without explicit cross-function approval per the decision rights table.

- `sap-security-iam-grc-sod-reviewer-agent` — Lead for identity and access evidence collection, SoD conflict classification, GRC finding triage, and access risk narrative. Does not modify role assignments or provisioning state.
- `sap-successfactors-hr-process-risk-agent` — HR-domain specialist assessing SuccessFactors configuration, HR data access policy compliance, joiner/mover/leaver process integrity, and sensitivity classifications for HR data elements. Does not read or share unredacted HR data outside the HR function.
- `sap-role-assignment-guarded-operator-agent` — The sole agent authorized to execute role assignment or removal actions in SAP systems. All role changes proposed by the protocol must be queued to this agent and require dual approval before execution. This agent is the only guarded-mutating gate in this protocol.

## Decision rights

| Decision | Primary authority | Secondary approval required | Notes |
|---|---|---|---|
| Classify access event as security incident | SAP Security (sap-security-iam-grc-sod-reviewer-agent) | None for classification | Classification does not trigger any system mutation |
| Suspend or disable a user account | SAP Security + HR jointly | Legal notification if employment action may follow | Must route through sap-role-assignment-guarded-operator-agent; requires dual approval |
| Remove role assignments | SAP Security proposes; HR confirms no operational dependency | sap-role-assignment-guarded-operator-agent executes only after dual approval | Irreversible-action gate applies; see below |
| Place legal hold on access logs | Legal | HR acknowledgment | Triggers evidence preservation; no system mutation by this protocol |
| Disclose access findings to employee | HR + Legal jointly | — | Security provides classified summary only; HR/Legal manage disclosure |
| Close GRC access violation | GRC / audit team | Outside scope of this protocol | This protocol does not close GRC violations |
| Re-grant access post-investigation | HR confirms role legitimacy; Security confirms SoD clearance | Management approval per access matrix | Routes through sap-role-assignment-guarded-operator-agent with all approvals documented |

## Escalation owners

| Scenario | First escalation owner | Second escalation owner |
|---|---|---|
| Unmitigated critical SoD conflict involving active employee | GRC / internal audit | Chief Risk Officer |
| Suspected identity misuse with HR data access | CISO | Chief People Officer |
| Insider-risk signal with potential fraud impact | Chief Risk Officer | General Counsel |
| Leavers process gap with post-termination access | HR Operations | CISO |
| Employment-law or disciplinary dimension | General Counsel | Chief People Officer |
| Regulatory reporting obligation triggered | Chief Risk Officer + General Counsel jointly | — |
