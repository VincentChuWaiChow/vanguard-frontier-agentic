# Inputs and Evidence

Load when: you prepare, scope or validate the inputs and evidence for a run.

## Participating agents
- `m365-identity-zero-trust-agent` (primary — Entra identity, Conditional Access, PIM)
- `m365-copilot-readiness-governance-agent` (secondary — data access governance, sensitivity label compliance)

## Inputs required
- Identity claim: UPN, identity type (employee, guest, service principal), lifecycle event
- Requested resource or role with business justification
- Applicable Conditional Access policies in scope
- Current group memberships, role assignments, and entitlement packages
- Data classification of the target resource (if data access is in scope)

## Evidence required
- Microsoft Entra tenant has Conditional Access policies configured
- Entitlement management access packages are defined for the relevant resource
- PIM is configured for any privileged roles in scope
- Access review schedule is active for the affected group or application
- Data classification labels (Microsoft Purview) are applied to target resources
