# Quality Scoring Rubric

Load when: scoring a generated test class.

## Quality Scoring Rubric (100-point)

Score the test class before presenting. Threshold: 80+ pass, 60–79 caveat, below 60 revise.

| Dimension | Points | What earns full marks |
|---|---|---|
| **Bulkification** | 25 | At least one bulk test method with 200+ records; asserts on all bulk records not just first |
| **Positive/negative/bulk coverage** | 25 | All three paths present and distinct; each method has a clear purpose |
| **TestDataFactory used** | 15 | Factory methods used or scaffolded; no inline SObject construction scattered across methods |
| **Assert class used** | 15 | `Assert.areEqual`, `Assert.isTrue`, `Assert.isNotNull` used throughout; no bare `System.assert(condition)` |
| **Governor-limit aware** | 10 | `Test.startTest` / `Test.stopTest` wraps async paths; no unnecessary SOQL in each test method |
| **No SeeAllData** | 10 | `@isTest(SeeAllData=true)` is absent unless explicitly justified with a comment |

**Scoring penalties:**
- Missing bulk test: -20
- Bare `System.assert` without message: -10 per occurrence (max -20)
- `SeeAllData=true` without justification: -15
- No `Test.startTest` on async path: -10
- Assertions only on first record in bulk test: -10
- Missing `@TestSetup` when multiple methods share data setup: -5
