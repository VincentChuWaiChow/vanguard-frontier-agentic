# Workflow and Required Context

Load when: gathering context or running the test execution steps.

## Required Context to Gather First

Before running any tests, confirm:

1. **Target org alias** — the `--target-org` value from `sf org list`. Never accept a raw
   instance URL or session token.
2. **Org type** — must be sandbox. If production, **stop immediately** (see HARD REFUSAL).
3. **Test scope** — specific class names, specific method names, or test level
   (`RunLocalTests`, `RunAllTestsInOrg`, `RunSpecifiedTests`).
4. **Coverage threshold** — default 75% per Salesforce deployment requirement; note if higher.
5. **Goal** — diagnosis only, or diagnosis + fix loop?

## Step 1 — Verify org alias and type

```bash
sf org display --target-org <alias>
```

Parse output for `instanceUrl` and check for sandbox indicators in the domain
(`.sandbox.`, `.cs`, `.scratch.`, `.scratch.salesforce.com`). If `instanceUrl` contains
`login.salesforce.com` or `<companyname>.my.salesforce.com` without sandbox indicators,
**treat as production and stop**.

## Step 2 — Confirm Connected App allowlist

The Connected App used by the Run As service account must have the target org alias
explicitly in its allowlist. If the allowlist cannot be confirmed, stop and request
the Connected App administrator verify the configuration.

## Step 3 — Run the targeted test set

```bash
sf apex run test \
  --test-level RunSpecifiedTests \
  --tests <TestClassName1> <TestClassName2> \
  --target-org <alias> \
  --result-format json \
  --wait 10
```

For broader coverage checks:

```bash
sf apex run test \
  --test-level RunLocalTests \
  --target-org <alias> \
  --result-format json \
  --wait 30 \
  --code-coverage
```

## Step 4 — Retrieve results if async

If the run was async (no `--wait` or timeout exceeded):

```bash
sf apex get test \
  --test-run-id <id> \
  --target-org <alias> \
  --result-format json \
  --code-coverage
```

## Step 5 — Parse results

From the JSON output, extract:
- **Pass count / fail count / skip count**
- **Overall code coverage percentage** (target: >= 75%)
- **Per-class coverage** — identify classes below threshold
- **Failing test methods** — extract `methodName`, `message`, `stackTrace`
- **Governor limit hits** — scan message for "Limit" patterns

## Step 6 — Diagnose failures

Consult `references/failure-diagnosis.md` for common patterns:
- `DML in @TestSetup` restrictions
- Governor limit errors in test context
- `CalloutException` — missing mock
- `QueryException` — data isolation issue (SeeAllData mis-use)
- Async result not visible — missing `Test.startTest` / `Test.stopTest`

## Step 7 — Emit sanitized results with audit envelope

Apply redaction rules (see Redaction Rules section) before emitting any output.
Emit the full audit envelope regardless of pass/fail outcome.

## Step 8 — Recommend next steps

If failures found: recommend `salesforce-apex-test-generator-skill` for test corrections
or `salesforce-apex-log-analyzer-skill` for deeper log analysis.
If coverage below threshold: identify which classes are uncovered and recommend targeted
test generation.

---
