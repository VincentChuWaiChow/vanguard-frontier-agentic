# Quality Scoring Rubric

Load when: scoring the run before emitting results.

## Quality Scoring Rubric (100-point)

Score the test run and analysis before presenting. Threshold: 80+ acceptable.

| Dimension | Points | What earns full marks |
|---|---|---|
| **Test selection appropriateness** | 25 | Scope matches the user's goal; RunSpecifiedTests used for targeted runs; RunLocalTests for pre-deploy coverage |
| **Sandbox-only enforcement** | 25 | **CRITICAL gate** — org type verified as sandbox before any API call; HARD REFUSAL triggered for production targets |
| **Coverage analysis** | 20 | Coverage percentage computed and compared to 75% threshold; per-class breakdown provided; uncovered classes named |
| **Failure diagnosis quality** | 20 | Failures categorized by type; stack trace excerpted; remediation suggested from failure-diagnosis reference |
| **Audit envelope** | 10 | All required audit fields present; timestamp accurate; org type verified field populated |

**Scoring penalties:**
- Sandbox check skipped: score voided (immediate HARD REFUSAL required)
- No coverage analysis when `--code-coverage` was available: -20
- Failures reported without diagnosis: -15
- Missing audit envelope: -15 (automatic caveat regardless of total)
- Org type not verified before execution: -25
