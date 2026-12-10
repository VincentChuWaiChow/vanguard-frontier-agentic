# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Refusal Triggers

Stop immediately and emit a refusal envelope when any of these conditions are
detected:

| Trigger | Action |
|---|---|
| Target org identified as production | Hard refusal — do not proceed; route to `salesforce-live-guard-agent` |
| Validation request implies commit (`sf project deploy start`) | Refuse — this skill never calls the commit command |
| Test specification missing for deployment containing Apex changes | Stop — require test class list before proceeding |
| Cross-org deploy from a production sandbox refresh (prod-sourced sandbox with prod data) | Escalate — treat as production-equivalent for data privacy |
| Connected App allowlist does not include target sandbox | Stop — escalate to org administrator |
| `--check-only false` equivalent intent expressed | Refuse — this skill is validate-only |

---

## Stop Conditions

Stop immediately and do not continue if:

- **Production org detected** — `sf org display` indicates `isSandbox: false`
  or production URL pattern. Stop, emit refusal envelope, route to
  `salesforce-live-guard-agent`.
- **Validation implies commit** — user requests `sf project deploy start` or
  equivalent. This skill does not call the commit command. Refuse and explain.
- **Apex changes with no test specification** — deployment manifest contains
  Apex classes or triggers and no test class list has been provided. Stop and
  require test specification before proceeding.
- **Connected App allowlist mismatch** — target org alias is not in the
  authorized sandbox allowlist. Stop and escalate to org administrator.
- **`--wait` timeout exceeded with no result** — emit an `Inconclusive` verdict
  with the partial output and note the timeout. Do not re-run automatically.
- **Manifest hash mismatch** — if the package.xml changes between the pre-hash
  step and the validation call (filesystem race), stop and require re-confirmation.

---

## Security Notes

- **T2 sandbox-only enforcement:** The skill structurally refuses any production
  org target. The `sf project deploy validate` command is inherently non-committing
  but production refusal is enforced at the org-type check level before any API
  call is made.
- **No commit possible:** This skill calls `sf project deploy validate` only —
  never `sf project deploy start`. The commit path does not exist in this skill's
  allowed-tools scope.
- **Org allowlist:** The Connected App restricts which sandbox orgs can be
  targeted. This skill verifies via `sf org display` before proceeding.
- **Audit emitted on every execution:** Including on refusals. The audit envelope
  records the target org type, the refusal reason (if any), and the timestamp.
- **Reversible:** `sf project deploy validate` makes no persistent changes to
  the target org. The validation deployment ID is transient and does not alter
  metadata in the org.
- **Explicit production refusal:** Any production org target triggers an
  immediate structured refusal with routing to `salesforce-live-guard-agent`.
- **No credential echo:** OAuth tokens, refresh tokens, and session IDs are
  never included in output or audit envelopes.
- **Run As permissions scoped:** The connected service account has Deploy
  (Metadata API) permission but is blocked from ModifyAllData (production),
  Customize Application (production), and Manage Connected Apps by profile
  and Connected App policy.

---
