# Quality Scoring Rubric

Load when: scoring mapping quality before emitting results.

## Quality Scoring Rubric (100-point)

Score every output before emitting. Threshold: 85+ ship, 70–84 ship with
caveat, below 70 reject and revise.

| Dimension | Points | What earns full marks |
|---|---|---|
| **API name accuracy** | 30 | Every standard field mapped to correct API name; custom fields flagged with `__c`; no typos or reversed lookups |
| **Type mismatch detection** | 25 | All HIGH and MEDIUM risk mismatches flagged with recommended transforms; no silently ignored mismatches |
| **Missing-field flagging** | 15 | All required Salesforce fields checked; clearly listed if absent from source; import will fail without them |
| **Picklist value normalization** | 15 | Case-sensitive picklist values verified; multi-value vs. single-value conflict flagged; API values used not display labels |
| **Special char / collision detection** | 15 | Column header special chars flagged; API name collisions detected; reserved word conflicts identified |

**Scoring penalties:**
- Missing a HIGH-risk type mismatch: -15 per missed mismatch
- Missing a required field from target object: -10
- Incorrect standard API name: -15 per error
- Multi-select picklist mapped to single picklist without flag: -20
- Lookup/relationship field mapped without upsert key guidance: -10

---
