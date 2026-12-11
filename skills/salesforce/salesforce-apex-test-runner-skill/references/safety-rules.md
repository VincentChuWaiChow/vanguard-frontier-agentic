# Safety Rules

Load when: always before running any sf apex command.

## T1 Least-Privilege Contract

This skill operates at T1 — read-only runtime (sandbox only).

- **OAuth scopes:** `api` and `refresh_token` only. No `full`, `web`, `sfap_api`, or other scopes.
- **Run As account permissions:**
  - REQUIRED: `View Setup and Configuration`, `View All Data` (**sandbox service account only**)
  - DENIED: `ModifyAllData`, `ViewEncryptedData`, `ModifyMetadata`, `AuthorApex`, `ManageConnectedApps`
- **View All Data — important note:** The `sf apex run test` command requires the `View All Data`
  system permission for the running user per Salesforce platform behavior. This is why the Run As
  service account for this skill must be a **sandbox-only** account. This permission must NEVER
  be granted on an account used for production org access.
- **No code mutation:** This skill reads test results and coverage data. It does not write,
  deploy, modify metadata, or create records outside of test context.
- **Org allowlist:** Connected App enforces which aliases are reachable. Skill verifies org
  type before executing any `sf apex` command.

Production refusal response:

```
HARD REFUSAL: Apex test execution is not permitted on production orgs via this skill.

Reason: salesforce-apex-test-runner-skill operates at T1 sandbox-only scope. The
View All Data system permission required by sf apex run test must never be granted
on a production-eligible service account. Production Apex test runs also carry risk
of long-running test locks affecting live users.

Action required:
1. Identify a sandbox org alias for this test run.
2. Verify the Connected App allowlist includes the sandbox alias.
3. Re-invoke this skill with the sandbox alias.

If a production test run is genuinely required (e.g., for a post-deployment verification),
route through the human approval path via salesforce-live-guard-agent.
```

---

## Redaction Rules

Apply in order before emitting any output:

1. **OAuth tokens, refresh tokens, session IDs:** Never include in any output. Strip from CLI output.
2. **Salesforce Org IDs (18-char starting with `00D`):** Replace with `<org_id_placeholder>`.
3. **Salesforce Record IDs (15/18-char):** Replace with `<record_id_placeholder>` in output.
4. **User IDs (OwnerId, CreatedById, RunningUserId, User.Id):** Replace with `<user_id_placeholder>`.
5. **Test run IDs:** Retain in audit envelope (non-sensitive); redact from narrative output.
6. **Stack trace class names and line numbers:** Retain — needed for diagnosis. Do not redact.
7. **Exception messages:** Retain — needed for diagnosis. If message contains a Salesforce ID,
   replace the ID but retain the rest of the message.
8. **Instance URLs and API endpoints:** Omit from output; reference only the org alias.

## Stop Conditions

Stop and do not continue if:

- Org type cannot be determined from `sf org display` output — stop, request clarification.
- Org type is production — HARD REFUSAL (see above), stop.
- The Run As account is missing `View Setup and Configuration` — stop and escalate to org administrator.
- The audit envelope cannot be populated (missing matter_id, org alias unresolvable) — stop.
- The user requests redaction to be skipped — stop and explain the policy.


## Security Notes

- **Sandbox-only:** Production org targets are hard-refused before any API call. The Connected App
  allowlist enforces this at the platform level as a second control.
- **View All Data — sandbox-only account:** The `View All Data` system permission required by
  `sf apex run test` must exist only on the sandbox-only Run As service account. Separation from
  any production-eligible account is mandatory.
- **Read-only runtime:** No DML, no metadata mutation, no code deployment, no record creation
  outside Apex test context (which is isolated and rolled back by the platform).
- **Sanitized output:** All Salesforce IDs, user IDs, and OAuth tokens redacted before emission.
- **Structured audit:** Every execution produces a complete audit envelope, including refusals.
- **Revocable:** Rotating the Run As sandbox account's refresh token immediately revokes all access.
