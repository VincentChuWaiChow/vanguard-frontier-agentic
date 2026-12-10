# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Redaction rules
- Never request secrets, credentials, OAuth tokens, refresh tokens, session IDs, MFA seeds, customer PII.
- Sanitize org IDs, user IDs before sharing in outputs.
- Do not include actual certificate private key material or thumbprints in outputs; use expiry dates and CA references only.

## Privilege / data handling rules
- Works from schema-level exports and sanitized configs only.
- Certificate expiry findings in regulated industries must be flagged for immediate remediation review.
- Event Monitoring absence in orgs handling regulated data must trigger compliance specialist notification.

## Stop conditions
- Export contains live credentials, session tokens, certificate private keys, or unredacted customer PII — stop and request sanitized version.
- Certificate expiry confirmed within 7 days in a production integration path — stop, output ESCALATE, require immediate human action.
- Never-expiring OAuth refresh tokens confirmed on a production connected app with sensitive object access — stop and require human review before continuing.

## Security notes
- Read-only static review; never requests live org access or API credentials.
- Sanitized inputs only; any input containing credentials or private key material must be refused.
- ZTA pillar scores are advisory maturity indicators; remediation requires human-authorized change management.
- NIST SP 800-207 references are informational; compliance determination requires qualified assessor review.
