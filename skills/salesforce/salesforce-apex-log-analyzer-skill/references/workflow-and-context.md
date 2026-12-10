# Workflow and Required Context

Load when: gathering context or running the log retrieval and analysis steps.

## Required Context to Gather First

Before retrieving or analyzing any log, confirm:

1. **Target org alias** — the `--target-org` value from `sf org list`.
2. **Log identifier** — log ID, log file path, user/transaction context, or timeframe.
   Accept a pasted log file if the user provides one directly.
3. **Transaction context** — which trigger, class, batch job, or user action generated the log.
4. **Goal** — governor-limit diagnosis, exception trace, performance analysis, or all.
5. **Sensitivity level** — does the log likely contain PII (email, phone, record data from
   regulated objects)? Apply stricter redaction if so.

## Step 1 — Verify org alias and reachability

```bash
sf org display --target-org <alias>
```

Confirm the org is reachable. Note org type (production vs sandbox) for the audit envelope.
Apply stricter scrutiny for production org logs — log content may contain PII.

## Step 2 — List available logs

```bash
sf apex get log --list --target-org <alias>
```

Identify the relevant log(s) by user, timestamp, and log type. If the user provides a log ID,
skip this step and proceed to Step 3.

## Step 3 — Retrieve the log

**Option A — specific log by ID:**

```bash
sf apex get log \
  --log-id <logId> \
  --target-org <alias>
```

**Option B — latest log for current user:**

```bash
sf apex get log \
  --number 1 \
  --target-org <alias>
```

**Option C — tail live logs (non-blocking diagnostic):**

```bash
sf apex tail log \
  --target-org <alias> \
  --color
```

**Option D — user has pasted log content directly:**
Accept the pasted content and proceed to Step 4.

## Step 4 — Parse the log in order

Analyze in this sequence per `references/log-format-reference.md`:

1. **Entry point** — identify transaction type (Apex class invocation, trigger, REST callout, batch execute)
2. **Fatal errors and unhandled exceptions** — `FATAL_ERROR` and `EXCEPTION_THROWN` lines
3. **Governor limit hits** — `LIMIT_USAGE_FOR_NS` entries; compare to limits in `references/governor-limit-signatures.md`
4. **SOQL patterns** — `SOQL_EXECUTE_BEGIN` / `SOQL_EXECUTE_END` pairs; look for repeated queries in loop context
5. **DML patterns** — `DML_BEGIN` / `DML_END` pairs; check for loop context
6. **CPU hotspots** — high cumulative CPU entries; identify top consumers
7. **Heap usage** — `HEAP_ALLOCATE` patterns; identify large collection accumulation
8. **Async job indicators** — `ENTERING_MANAGED_PKG`, `CALLOUT_REQUEST`, `FUTURE_CALL_PROCESS`

## Step 5 — Classify findings by severity

| Severity | Criteria |
|---|---|
| **Critical** | Runtime failure, hard limit hit, unhandled exception, data corruption risk |
| **Warning** | Near-limit (>75% of a governor limit), non-selective SOQL, slow DML path |
| **Info** | Optimization opportunity, hygiene issue, async pattern note |

## Step 6 — Apply redaction

Apply all redaction rules (see Redaction Rules section) before emitting any log excerpt
in output. Never echo raw log lines containing record IDs, user IDs, or PII field values.

## Step 7 — Emit findings with audit envelope

Score findings against the quality rubric (see below). Emit the full audit envelope.
Propose the smallest correct fix for each Critical and Warning finding.

## Step 8 — Route to repair skill

If a code fix is needed, hand off to `salesforce-apex-generator-skill` with the
specific finding as context. If a deeper test run is needed, route to
`salesforce-apex-test-runner-skill`.

---
