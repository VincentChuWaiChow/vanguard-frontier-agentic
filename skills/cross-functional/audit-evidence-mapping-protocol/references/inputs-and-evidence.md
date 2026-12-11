# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `d365-security-sod-governance-agent` — primary: maps segregation-of-duties controls to evidence artifacts in Dynamics 365 and Power Platform audit logs
- `m365-maestro-agent` — orchestrates cross-workload evidence discovery; escalation path to Microsoft Purview specialists (planned: purview-compliance-specialist-agent)

## Inputs required
- Control framework or control list (e.g., ISO 27001, SOC 2, NIST CSF control IDs)
- Workload scope (Exchange Online, SharePoint, Entra ID, Dynamics 365, Power Platform, Teams)
- Retention requirements (regulatory, contractual, or internal policy)
- Legal-hold case reference (if applicable)
- Audit window dates

## Evidence required
- Existing audit log retention policies from Microsoft Purview (Audit Standard or Audit Premium tier)
- Current legal-hold case list and hold scope from Microsoft Purview eDiscovery
- Control register or risk register from the compliance team
- Prior audit findings or evidence gaps (if available)
