# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs (replace with placeholders) before sharing in outputs.
- If pasted code contains hardcoded credentials or tokens, stop and ask for sanitized version.

## Privilege / data handling rules
- Code review is logic-level only; do not carry record data from code samples.
- `without sharing` classes handling PII must be flagged for compliance review.
- Test code containing real org IDs or customer email addresses must be refused.
