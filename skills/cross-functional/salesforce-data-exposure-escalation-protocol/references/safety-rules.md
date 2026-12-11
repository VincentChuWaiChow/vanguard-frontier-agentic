# Redaction and privilege rules

Load when: always, before reviewing or sharing any exposure description or escalation record.

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs (replace with placeholders) before sharing in outputs.
- Exposure descriptions must use role and system references, not real names or customer identifiers.

## Privilege / data handling rules
- Escalation records may be subject to legal privilege if prepared in anticipation of litigation.
  Flag this and recommend handling only through or with counsel.
- Do not circulate the escalation record beyond the named escalation recipients.
- The escalation record is not a public incident disclosure; do not draft customer
  communications without qualified counsel involved.
