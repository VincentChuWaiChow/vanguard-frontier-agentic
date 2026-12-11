# Quality Scoring Rubric

Load when: scoring the analysis before emitting results.

## Quality Scoring Rubric (100-point)

Score the analysis quality before presenting. Threshold: 80+ acceptable.

| Dimension | Points | What earns full marks |
|---|---|---|
| **Governor-limit identification** | 25 | All governor limit hits identified with limit name, current value, and limit ceiling; near-limit warnings included |
| **Root cause clarity** | 25 | Each finding traces to a specific class, method, and line number; not just "SOQL limit hit" but "AccountSelector.getByOwner line 45 in loop at TriggerHandler line 12" |
| **SOQL N+1 detection** | 15 | Repeated `SOQL_EXECUTE_BEGIN` entries in loop context identified and the responsible pattern named |
| **Sanitization quality** | 15 | All record IDs, user IDs, and PII values redacted in output; no raw log lines echoed; audit envelope populated |
| **Handoff routing** | 10 | Each Critical/Warning finding includes a specific next action and the skill to route to |
| **Audit envelope** | 10 | All required fields present; log ID hashed if PII risk; timestamp accurate |

**Scoring penalties:**
- Raw log lines with record IDs echoed: -20 (immediate caveat)
- Governor limit hit identified but not traced to source: -15
- SOQL in loop not flagged: -15
- Missing audit envelope: -15
- PII field values in output: score voided (immediate reject)
