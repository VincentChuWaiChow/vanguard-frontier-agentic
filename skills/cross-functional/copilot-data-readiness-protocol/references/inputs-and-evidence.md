# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `m365-copilot-readiness-governance-agent` (primary — oversharing assessment, sensitivity labels, DLP, permissions baseline)
- `m365-identity-zero-trust-agent` (secondary — Conditional Access, identity-layer least privilege)
- `copilot-governance-maestro-agent` (cross-pillar sign-off and final readiness gate)

## Inputs required
- Tenant-level SharePoint sharing settings and EEEU (Everyone except external
  users) status
- Microsoft Purview DSPM Data Risk Assessment output (or permission to run one)
- SharePoint Advanced Management (SAM) Content Management Assessment output
- List of user groups proposed for Copilot enablement
- Existing sensitivity label taxonomy and publishing scope
- DLP policy inventory for Microsoft 365 workloads

## Evidence required
- Microsoft Purview is deployed and DSPM is active
- SharePoint Advanced Management is licensed and configured
- Sensitivity labels are published to users in scope
- Purview Audit is enabled for Copilot interaction activity
- A data owner is identified for each high-risk site
