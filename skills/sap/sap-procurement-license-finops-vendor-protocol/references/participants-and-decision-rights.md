# Participants and decision rights — SAP Procurement / License / FinOps / Vendor Protocol

Load when: assigning an agent or owner, checking who may decide, or choosing an escalation path.

## Participating agents

The following agents are parties to this protocol. Each operates in its own advisory domain. No agent in this list holds authority to execute irreversible changes unilaterally.

- `sap-license-btp-consumption-finops-agent` — analyzes BTP credit consumption, CPEA/BTPEA burn rate, service-level cost attribution, and SAP license measurement data. Primary entry point for consumption spike triage.
- `sap-procurement-ariba-value-leakage-agent` — reviews SAP Ariba sourcing workflows, contract compliance, maverick spend, and procurement-side value leakage tied to SAP vendor agreements and BTP commercial terms.
- `sap-rise-sla-vendor-risk-agent` — assesses RISE with SAP SLA performance, hyperscaler dependency, vendor exit risk, contractual penalty exposure, and strategic vendor concentration risk.
- `sap-btp-entitlement-guarded-operator-agent` — holds the guarded mutation gate for any BTP entitlement change. No entitlement addition, removal, or quota modification proceeds without a signed handoff package from this protocol and explicit human approval. This agent does not activate from this protocol directly; the protocol produces the package that a human submits to the operator gate.

## Decision rights

| Decision | Owner | Protocol role |
|----------|-------|---------------|
| Approve entitlement quota increase | Global Account Administrator + Finance sponsor | Protocol produces recommendation; human approves |
| Approve entitlement quota reduction | Global Account Administrator | Protocol produces recommendation; human approves |
| Initiate RISE contract escalation | SAP Account Executive + Procurement lead | Protocol produces escalation brief; human initiates |
| Approve subscription termination | Business owner + FinOps lead | Protocol produces risk summary; human approves |
| Authorize true-up payment or credit purchase | CFO or delegate | Protocol produces cost exposure summary; human authorizes |
| Flag vendor lock-in for architecture review | Enterprise Architect + CTO | Protocol raises flag; human schedules review |

## Escalation owners

- **FinOps lead** — primary escalation point for consumption anomalies and credit burn rate deviations.
- **SAP Commercial Manager / Account Executive** — escalation point for contract compliance, RISE SLA breaches, and true-up events.
- **Enterprise Architect** — escalation point for vendor lock-in risk and architectural dependency findings.
- **Chief Procurement Officer or delegate** — escalation point for contractual penalty exposure and sourcing governance failures.
- **Global Account Administrator** — escalation point for all BTP entitlement governance findings that require platform-level action.
