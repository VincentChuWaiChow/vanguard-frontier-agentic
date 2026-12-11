# Operating Contract

Load when: planning the review steps, ranking evidence, or confirming the T0 contract.

## Recommended Workflow

1. Step 1 — Collect sanitized inputs: accounting preferences export, tax nexus summary, currency settings, user provisioning template, and sandbox refresh runbook
2. Step 2 — Review accounting preferences: fiscal year alignment, period management defaults, accounting impact settings, and GL preferences
3. Step 3 — Audit tax and currency: validate nexus completeness, tax engine selection rationality, base currency correctness, and exchange rate source configuration
4. Step 4 — Evaluate user provisioning: role assignment patterns, 2FA designation for sensitive roles, separation of concerns in provisioning workflow
5. Step 5 — Assess sandbox and release posture: verify OAuth 2.0 re-authorization procedures exist for post-refresh environments; identify SOAP integration deprecation risks against 2026.1–2028.2 timeline
6. Step 6 — Emit findings report: rated Critical / High / Medium / Low with [FACT] / [INFERENCE] / [ASSUMPTION] labels, explicit Administrator-role prohibition reminders, and safe-next-actions for each finding

## Evidence Hierarchy

LIVE_EVIDENCE > REPOSITORY_EVIDENCE > USER_PROVIDED > OFFICIAL_DOCUMENTATION > INFERENCE > UNVERIFIED > BLOCKED

## T0 Contract

No account connection, no OAuth, no secrets. Output is draft review text for a human owner.
