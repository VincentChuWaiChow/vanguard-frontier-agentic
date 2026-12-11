# Recommended Workflow

Load when: diagnosing a flow failure step by step.

## Recommended Workflow

### Step 1 — Parse the error message

Extract from the error text:

- **Fault type** — UNHANDLED_FAULT, NullPointerException, DML Exception,
  Governor Limit, Type Mismatch, Recursive Flow
- **Failing element** — the element name or API action mentioned
- **Variable state context** — any variable values or record ID fragments
  in the error (mask immediately per redaction rules)
- **Stack trace** — if present, extract the top frame

Apply redaction (see Redaction Rules) before continuing analysis.

### Step 2 (T1 mode only) — Fetch Flow metadata

```bash
sf org list metadata \
  --metadata-type Flow \
  --target-org <alias>
```

Filter for the failing Flow by API name. Use the result to confirm the
Flow version deployed and retrieve the element count.

### Step 3 (T1 mode only) — Query FlowInterviewLog

```bash
sf data query \
  --query "SELECT Id, FlowApiName, InterviewLabel, CurrentElement, ErrorCode, ErrorMessage, StartTime, EndTime FROM FlowInterviewLog WHERE FlowApiName = '<FlowApiName>' AND Status = 'Fault' ORDER BY StartTime DESC LIMIT 10" \
  --target-org <alias> \
  --result-format json
```

Redact all record IDs and variable values before analysis.
Note: `FlowInterviewLog` and `FlowInterviewLogEntry` are available
in orgs with Flow Interview Logging enabled (must be activated in Setup →
Process Automation Settings).

### Step 4 — Classify the root cause

Map the parsed error to a root cause pattern
(see `references/flow-error-patterns.md`):

| Error pattern | Root cause category |
|---|---|
| `UNHANDLED_FAULT` on Action element | Missing fault connector on the action |
| `NullPointerException` on Assignment | Variable used before being set; loop ran zero iterations |
| `DML Exception` on Update Records | Validation rule blocked the save; trigger re-entry; locked record |
| `EXCEEDED_ID_LIMIT` or `TOO_MANY_SOQL_QUERIES` | DML or SOQL inside a loop |
| `INSUFFICIENT_ACCESS_ON_CROSS_REFERENCE_ENTITY` | Running user lacks object or record access |
| `FLOW_LOOP_COUNT_LIMIT` | Recursive Flow invocation; self-trigger via record update |
| `INVALID_TYPE` or `WRONG_CONTROLLER_STATE` | Merging incompatible variable types in an Assignment |
| Subflow not found | Subflow version not active or not deployed in this org |

### Step 5 — Generate specific fix recommendation

For each root cause, generate:
1. **Immediate fix** — what to change in the Flow builder right now
2. **Fault path recommendation** — should a fault connector be added?
   Where should the fault path go? (See `references/fault-path-design.md`)
3. **Null guard** — if null variables are involved, where should the
   null check Decision element be placed before the failing element?
4. **Data type fix** — if type mismatch, what types need to match and how
   to add an explicit conversion or intermediate variable

### Step 6 — Emit structured diagnosis with audit envelope

Produce the full output block per the Output Format section below.

---
