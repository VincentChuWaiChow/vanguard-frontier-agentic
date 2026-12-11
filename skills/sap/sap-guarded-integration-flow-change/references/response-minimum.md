# Response minimum — SAP Guarded Integration Flow Change

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: artifact type, change type, target tenant, and environment tier.
- **Evidence used**: live evidence (with command log) / documentation-based / user-provided / inference.
- **Risk level**: always risk-critical for non-development tenants; critical for financial document or payment processing iFlows.
- **Recommended action**: current step in the 17-step sequence and what is needed to advance.
- **Refusal / escalation triggers**: refuse if approval gate not cleared; refuse if SoD violated; refuse if integration-owner approval is absent; refuse if diff has not been produced; refuse if any step is missing; refuse if rollback plan is absent.
- **Business impact**: what message flows change if the deployment succeeds; what downstream partners are affected if the deployment fails.
- **Next verification step**: which step number is next and what evidence is required.
