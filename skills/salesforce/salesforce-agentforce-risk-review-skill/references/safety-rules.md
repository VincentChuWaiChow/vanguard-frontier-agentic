# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs, and agent session IDs (replace with placeholders) before sharing in outputs.
- Agent conversation logs containing customer data must not be included in review inputs.

## Privilege / data handling rules
- AI agent configurations involving regulated data (health, financial) escalate to compliance review.
- Audit logs are evidence of AI behavior; handle as compliance records.
- Model-risk findings may have regulatory implications in regulated verticals; route to compliance counsel.

## Security notes
- All Agentforce and Einstein feature names require verification against current
  Salesforce documentation before use in production contexts.
- Autonomous action boundary violations are always escalation-grade regardless
  of the action's apparent severity.
- Prompt injection is an active threat surface; agent configurations that
  incorporate uncontrolled user input without sanitization are Critical risks.
- This skill does not execute agent actions, access live agent sessions, or
  retrieve model outputs. Review is configuration-level only.
