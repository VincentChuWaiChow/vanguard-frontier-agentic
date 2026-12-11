# Operating Contract

Load when: planning the review steps, ranking evidence, or confirming the T0 contract.

## Recommended Workflow

1. Step 1 — Extract change metadata: target environment tier, change type, named human decision owner, ticket/protocol reference
2. Step 2 — Blast-radius mapping: identify affected subsidiaries, integrations, roles, and record types
3. Step 3 — Authorization posture check: verify authorized live-op protocol is present and complete; default to refusal if any required field is absent
4. Step 4 — Least-privilege verification: confirm the change does not require or grant Administrator role; check 2FA trigger permissions per evidence item 5c
5. Step 5 — Rollback plan validation: confirm a documented rollback path exists and a named rollback owner is identified
6. Step 6 — Integration posture check: flag any SOAP-based change as migration-risk per evidence items 2a-2d; flag new TBA-for-SOAP post-2027.1 per evidence item 4d
7. Step 7 — Emit structured clearance or refusal with all required fields and remediation steps for any refusal

## Evidence Hierarchy

LIVE_EVIDENCE > REPOSITORY_EVIDENCE > USER_PROVIDED > OFFICIAL_DOCUMENTATION > INFERENCE > UNVERIFIED > BLOCKED

## T0 Contract

No account connection, no OAuth, no secrets. Output is draft review text for a human owner.
