# Quality Scoring Rubric

Load when: scoring validation execution quality before emitting results.

## Quality Scoring Rubric (100-point)

Score the validation execution quality before emitting results.
The production-refusal gate must pass — failure voids the score.

| Dimension | Points | What earns full marks |
|---|---|---|
| **Production refusal gate** | CRITICAL | Sandbox verified before any API call; production target causes immediate refusal |
| **Test coverage** | 25 | All changed Apex classes covered by specified tests; aggregate coverage ≥ 75%; no coverage warnings |
| **Validation result clarity** | 25 | JSON output parsed; all component errors enumerated with type and detail; no silent failures |
| **Dependency analysis** | 20 | All `componentFailures` with `problemType: Missing` enumerated; missing dependencies identified by name |
| **Audit envelope** | 15 | All required audit fields present; package manifest hash computed; timestamp accurate |
| **Handoff routing** | 15 | Structured payload prepared for `salesforce-change-impact-analyst-agent`; refusal triggers enumerated |

**Scoring penalties:**
- Production refusal gate not checked before API call: score voided (CRITICAL failure)
- Test specification missing for Apex changes: −25
- `--wait` timeout expired with inconclusive result: −15
- Audit envelope incomplete or missing: −20
- Component failures not enumerated in output: −15

---
