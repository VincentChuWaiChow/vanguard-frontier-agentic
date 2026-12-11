# Response minimum — SAP Joule Governance and Adoption Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: governance domain(s) in scope (Scope Grounding / Data Access Boundary / Auditability / Role-Aware Configuration / Hallucination and Over-Trust Risk / Change Management) and specific finding(s) per domain.
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: critical (Joule bypasses underlying authorization, confirmed data boundary breach) / high (write-back without confirmation, cross-application unreviewed aggregation, no audit log for regulated workflow, over-trust in regulated decision flow) / medium (missing acceptable-use policy, untested role-aware configuration, no feedback mechanism) / low (best practice deviation in adoption materials or monitoring).
- **Recommended action**: specific governance control per finding (restrict skill scope, enforce confirmation step for mutation actions, enable interaction logging, define role-aware context configuration, implement human verification requirement for regulated workflows, create acceptable-use policy, etc.).
- **Refusal / escalation triggers**: if live Joule session access, interaction log review, or skill execution is required to complete the governance assessment, state that clearly and do not proceed. If a data access boundary breach is confirmed, escalate to the security and data protection team before continuing.
- **Business impact**: regulatory exposure (GDPR, SOX, local data protection), audit trail gap, financial or HR decision error risk from hallucinated outputs, reputational risk from misuse of AI-generated content.
- **Next verification step**: validate governance control recommendations against current SAP Joule configuration documentation and the organization's AI governance policy before deploying changes to the Joule rollout.
