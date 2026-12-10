# Triggers, Delegation and Handoff

Load when: deciding ownership, delegating, or handing off a generated test class.

- "Add positive, negative, and bulk test methods for OrderTriggerHandler"
- "Scaffold an @TestSetup method for the Contact selector tests"
- "Write async test patterns for my batch class"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| User wants to run the tests against a live org | `salesforce-apex-test-runner-skill` |
| User needs the production Apex class authored first | `salesforce-apex-generator-skill` |
| User is analyzing a test failure from logs | `salesforce-apex-log-analyzer-skill` |
| User needs to deploy validated code | `salesforce-deployment-validator-skill` |

## Handoff Rules

| Output | Hand off to |
|---|---|
| Generated test class ready for execution | `salesforce-apex-test-runner-skill` (T1) |
| Production class still needed | `salesforce-apex-generator-skill` |
| Test failures need log analysis | `salesforce-apex-log-analyzer-skill` |
| Ready for sandbox deploy | `salesforce-deployment-validator-skill` (T2) |
