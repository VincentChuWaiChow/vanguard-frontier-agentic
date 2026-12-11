# Triggers, Delegation and Handoff

Load when: deciding ownership, delegating, or handing off a finding.

- "I got an unhandled exception in my batch job — here is the log"
- "Check if my Queueable is completing successfully in the async log"
- "Retrieve the latest log for user jsmith@myorg.sandbox and diagnose it"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| User wants to run Apex tests (not read logs) | `salesforce-apex-test-runner-skill` |
| Static code review without log evidence | `salesforce-apex-lwc-code-review-skill` |
| Generate a fix for the identified code problem | `salesforce-apex-generator-skill` |
| Agentforce session traces / parquet telemetry | `salesforce-agentforce-stdm-observer-skill` |
| SOQL query performance analysis without logs | `salesforce-soql-explorer-skill` |

## Handoff Rules

| Finding | Hand off to |
|---|---|
| Code fix needed (SOQL in loop, DML pattern, exception handling) | `salesforce-apex-generator-skill` |
| Test coverage gap surfaced by log | `salesforce-apex-test-generator-skill` |
| Verification run needed after fix | `salesforce-apex-test-runner-skill` |
| Permission or FLS finding in log | `salesforce-permission-model-review-skill` |
| Agentforce / Einstein AI trace in log | `salesforce-agentforce-stdm-observer-skill` |
| Critical finding needing deployment review | `salesforce-deployment-validator-skill` |

Required handoff fields: `matter_id`, `audit_envelope`, `findings` (sanitized), `next_steps`.
