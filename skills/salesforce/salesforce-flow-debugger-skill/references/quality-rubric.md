# Quality Scoring Rubric

Load when: scoring diagnosis quality before emitting results.

## Quality Scoring Rubric (100-point)

Score every diagnosis before emitting. Threshold: 80+ ship, 60–79 ship
with caveat, below 60 reject and request more context.

| Dimension | Points | What earns full marks |
|---|---|---|
| **Root cause clarity** | 30 | Specific error type identified; failing element named; cause-and-effect chain explained in plain language |
| **Fix suggestion specificity** | 25 | Tells admin which element to click, which property to change, and what value to set — not "check the data" |
| **Fault path recommendation** | 20 | Recommends adding fault connector where missing; describes where fault path should end (screen, log, email) |
| **Data type analysis** | 15 | Identifies mismatched variable types; names correct types and where to set them |
| **Redaction quality** | 10 | All record IDs, variable values, and user IDs masked in output and audit envelope |

**Scoring penalties:**
- Generic recommendation ("check the error") with no specific element: -25
- Missing fault path guidance when UNHANDLED_FAULT is the error type: -20
- Unredacted record ID or user ID in output: -30 (immediate caveat)
- Incorrect fault type classification: -20

---
