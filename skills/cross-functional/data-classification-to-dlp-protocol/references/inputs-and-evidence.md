# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `m365-copilot-readiness-governance-agent` — primary: assesses Microsoft 365 data classification readiness, sensitivity label taxonomy, and Copilot surface area data protection gaps
- `power-platform-governance-dataverse-security-agent` — secondary: assesses Dataverse environment data classification, column-level security, and Power Platform DLP policy alignment
- `m365-maestro-agent` — orchestrates cross-workload classification and DLP review; escalation path to Microsoft Purview information protection specialists (planned: purview-information-protection-specialist-agent)

## Inputs required
- List of data types in scope (e.g., customer PII, financial records, health data, intellectual property, confidential business data)
- Workload scope (Exchange Online, SharePoint, OneDrive, Teams, Dataverse, Power Platform connectors)
- Existing sensitivity label taxonomy (if any)
- Existing DLP policies (if any)
- Regulatory or contractual requirements driving classification (e.g., GDPR, HIPAA, internal policy)

## Evidence required
- Current sensitivity label list from Microsoft Purview Information Protection (exported summary)
- Current DLP policy list and policy locations from Microsoft Purview (exported summary)
- Label adoption report or usage data (if available)
- Power Platform DLP connector policy list for in-scope environments
- Data inventory or data map for in-scope workloads (if available)
