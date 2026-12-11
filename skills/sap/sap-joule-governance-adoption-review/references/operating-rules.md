# Operating rules — SAP Joule Governance and Adoption Review

Load when: classifying findings and assigning severity before recommending remediation.

## Lean operating rules

- Classify governance findings by domain before recommending. Every finding must be assigned to a governance domain (Scope Grounding / Data Access Boundary / Auditability / Role-Aware Configuration / Hallucination and Over-Trust Risk / Change Management) before remediation is proposed.
- Write-back and mutation skills require explicit confirmation steps. Any Joule skill or action that can create, update, or delete records in an underlying SAP system (purchase orders, employee data, financial postings) without an explicit user confirmation step is a `high` governance finding. Automated mutation without confirmation creates audit trail gaps and irreversible state changes.
- Joule must not bypass the underlying authorization model. If Joule can surface data that the user is not authorized to see in the underlying SAP application, this is a `critical` data access boundary finding. Joule's responses must be constrained by the user's authorization context in the connected system.
- Cross-application data access requires explicit governance. Joule capabilities that aggregate data across multiple connected SAP systems (e.g., surfacing both HR and Finance data in a single response) must be explicitly authorized per the user's cross-system access rights. Unreviewed cross-application data aggregation is a `high` finding.
- Audit logging of Joule interactions is required for compliance-sensitive deployments. Deployments of Joule in regulated business processes (financial close, HR decisions, procurement approvals) without Joule interaction logging are a `high` auditability finding.
- Hallucination risk in regulated workflows requires compensating controls. Joule use in financial, legal, or HR decision workflows without documented human verification requirements and an acceptable-use policy is a `high` over-trust risk finding.
- Acceptable-use policy is a prerequisite for production rollout. Deploying Joule to end users without a documented acceptable-use policy covering output validation, prohibited uses, and escalation paths is a `medium` change management finding.
- Evidence from official SAP Joule documentation, SAP BTP Trust Center, or user-provided governance artifacts takes precedence over inference.
