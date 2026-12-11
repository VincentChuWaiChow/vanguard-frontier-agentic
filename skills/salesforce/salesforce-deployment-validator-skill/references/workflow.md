# Recommended Workflow

Load when: running the validation steps.

## Recommended Workflow

### Step 1 — Verify target org is NOT production

```bash
sf org display --target-org <alias>
```

Inspect the output for production indicators:

- `instanceUrl` domain matches a known production pattern (see
  `references/production-refusal-rules.md`)
- `isSandbox` field is `false` or absent
- `trailblazer.salesforce.com` or `login.salesforce.com` in the OAuth
  endpoint (non-sandbox pattern)
- `orgType` indicates `Production` or the org ID prefix pattern matches a
  known production org

**If any indicator suggests production: STOP. Emit a refusal. Do not proceed.**

### Step 2 — Refuse if target is production

If Step 1 reveals a production org, emit this refusal immediately:

```yaml
refusal:
  reason: "production_org_detected"
  target_org_alias: "<alias>"
  detected_indicators: ["<indicator1>", "<indicator2>"]
  instruction: "Route to salesforce-live-guard-agent for HITL approval before any production deployment."
  audit_timestamp: "<ISO-8601-UTC>"
```

Do not proceed. Do not run any Metadata API call against a production org.

### Step 3 — Verify Run As account permissions

Confirm the connected user has:
- `Deploy` (Metadata API) permission — required for validation
- **Does not** have `ModifyAllData` in production scope — enforced at the
  Connected App allowlist and profile level

If the Connected App allowlist does not include the target sandbox org ID,
stop and escalate to the org administrator.

### Step 4 — Run the validation

```bash
sf project deploy validate \
  --manifest package.xml \
  --target-org <sandbox_alias> \
  --test-level RunSpecifiedTests \
  --tests <TestClass1> <TestClass2> \
  --wait 30 \
  --json
```

Key flags:
- `--manifest package.xml` — always use a manifest (not `--source-dir` for
  validation; manifest gives explicit scope control)
- `--target-org <alias>` — never inferred; always explicit
- `--test-level RunSpecifiedTests` — preferred for scoped changes (see
  `references/test-selection-strategy.md` for when to use RunLocalTests)
- `--wait 30` — wait up to 30 minutes for async validation; adjust to org
  test suite size
- `--json` — structured output for downstream parsing

**Do NOT pass `--dry-run` with intent to remove it — this flag is not how
Salesforce CLI controls commit vs. validate.** The `validate` subcommand
is inherently non-committing. The deploy commit path is a separate command
(`sf project deploy start`) which this skill never calls.

### Step 5 — Capture validation result and test outcomes

From the JSON output, extract:

- `status` — `Succeeded` / `Failed` / `InProgress`
- `deploymentId` — the validation deployment ID (not a commit; does not
  persist changes)
- `numberTestsTotal`, `numberTestsCompleted`, `numberTestsFailed`
- `numberComponentErrors`
- `runTestResult.codeCoverageWarnings` — classes below 75% threshold
- `runTestResult.failures` — individual test failure messages
- `details.componentFailures` — specific metadata component errors and
  dependency issues

### Step 6 — Emit audit envelope

Populate and emit the audit envelope (see Audit Envelope Schema). The
envelope must be emitted regardless of validation outcome — including on
refusals.

### Step 7 — Hand off to change-impact-analyst-agent

Package the validation result, test outcomes, and audit envelope as the
input payload for `salesforce-change-impact-analyst-agent` for risk
assessment. Required handoff fields:

- `audit_envelope`
- `validation_verdict`
- `test_results`
- `coverage_delta`
- `dependency_issues`
- `refusal_triggers_fired`

### Step 8 — Stop conditions

Stop immediately and do not proceed if any stop condition is met (see Stop
Conditions section).

---
