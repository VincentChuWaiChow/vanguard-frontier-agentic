# Triggers, Delegation and Handoff

Load when: deciding ownership, delegating, or handing off a result.

- "Check code coverage for the Order trigger after my last change"
- "Run specific test methods: AccountServiceTest.testBulkSuccess"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| User needs test classes authored | `salesforce-apex-test-generator-skill` |
| User needs production Apex authored | `salesforce-apex-generator-skill` |
| Debug log analysis without running | `salesforce-apex-log-analyzer-skill` |
| Static code review of test code | `salesforce-apex-lwc-code-review-skill` |
| Sandbox deploy and validate | `salesforce-deployment-validator-skill` |

## Handoff Rules

| Finding | Hand off to |
|---|---|
| Test failures needing code fixes | `salesforce-apex-test-generator-skill` |
| Coverage gaps needing new test methods | `salesforce-apex-test-generator-skill` |
| Log-level failure requiring debug analysis | `salesforce-apex-log-analyzer-skill` |
| All tests pass with coverage met | `salesforce-deployment-validator-skill` |
| Production target attempted | `salesforce-live-guard-agent` (human approval path) |
