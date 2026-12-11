# Participants and decision rights — SAP Release Cutover Finance Controls Protocol

Load when: assigning an agent or owner, checking who may decide, or choosing an escalation path.

## Participating agents

The following agents operate within this protocol. Each holds a defined role and must not act outside its lane without explicit cross-function approval per the decision rights table.

- `sap-release-change-collision-agent` — Release management specialist responsible for transport dependency analysis, change collision detection, release schedule governance, and production freeze enforcement. Assesses transport content, identifies conflicts, and confirms release window eligibility. Does not import transports.
- `sap-data-migration-cutover-readiness-agent` — Cutover readiness specialist assessing data migration completeness, cutover checklist status, go-live readiness scoring, and rollback trigger conditions. Does not execute cutover scripts or migration programs.
- `sap-finance-fico-controls-agent` — Finance Controls specialist assessing the financial impact of transports, configuration changes, and cutover events on FICO configuration integrity, posting period controls, financial statement accuracy, SOX IT general controls, and period-end close sequencing. Does not modify financial configuration.
- `sap-guarded-transport-import-operator-agent` — The sole agent authorized to execute transport import actions in SAP systems. All transport imports proposed by this protocol must be queued to this agent and require all approvals listed in the decision rights table before execution. This agent is the primary guarded-mutating gate for release actions in this protocol.
- `sap-hypercare-incident-commander-agent` — Hypercare coordination specialist responsible for incident triage, severity classification, resolution path governance, business impact assessment, and escalation to SAP Support or escalation management. Does not execute production changes directly; routes approved corrections through the guarded-transport-import-operator-agent.

## Decision rights

| Decision | Primary authority | Secondary approval required | Notes |
|---|---|---|---|
| Approve transport import to production outside a freeze | Release Manager | Business Process Owner (affected process) + Finance Controls (if financial impact) | Executes via sap-guarded-transport-import-operator-agent |
| Approve freeze exception for critical production correction | CISO or Release Governance Board | Finance Controls (mandatory) + CIO or delegate | Written justification and risk acceptance required |
| Declare go/no-go for cutover | Project Steering Committee or designated Go-Live Authority | Finance Controls sign-off + Business Process Owner sign-off for each in-scope process | All checklist items must be confirmed green or exceptions documented with acceptance |
| Invoke production rollback | Release Manager (with CIO notification) | Finance Controls (if financial configuration is being rolled back) | Rollback trigger conditions must be met; rollback plan must be pre-approved |
| Extend production freeze | CIO or Release Governance Board | Finance Controls concurrence | Written communication to all stakeholders required |
| Classify a hypercare incident as critical | sap-hypercare-incident-commander-agent | Business Process Owner acknowledgment | Critical classification triggers SAP escalation path and executive notification |
| Approve a production correction transport during hypercare | sap-hypercare-incident-commander-agent + Release Manager | Finance Controls (if financial impact) | Executes via sap-guarded-transport-import-operator-agent after all approvals |
| Close hypercare and transition to steady state | Project Steering Committee | Release Manager + Finance Controls | Requires no open critical or high incidents and stable KPI baselines |

## Escalation owners

| Scenario | First escalation owner | Second escalation owner |
|---|---|---|
| Transport import causes financial statement impact in current period | Finance Controls lead | CFO and external auditor notification |
| Production freeze exception request for a non-critical change | Release Governance Board | CIO |
| Cutover go/no-go blocked due to open financial migration items | Project Steering Committee | CFO |
| O2C or P2P disruption causing revenue or liability impact during hypercare | sap-hypercare-incident-commander-agent | CFO + CIO |
| Inventory valuation error affecting balance sheet in closed period | Finance Controls lead | CFO + external auditor notification |
| Revenue recognition configuration error affecting recognized revenue | Finance Controls lead + General Counsel | CFO + external auditor notification |
| Rollback invoked for a financial configuration transport | Finance Controls lead | CFO + CIO |
| SOX IT general control failure identified during release or cutover | Internal Audit | CFO + Chief Compliance Officer |
