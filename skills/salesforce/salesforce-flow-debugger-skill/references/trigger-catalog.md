# Trigger Catalog and Delegation

Load when: deciding whether this skill owns the task or which skill to delegate to.

## When This Skill Owns the Task

Use `salesforce-flow-debugger-skill` when the work is to **diagnose why
a Flow failed or is not working**:

- "My Flow failed with: 'This record failed to save because...'"
- "Here's the Flow Interview log — what went wrong?"
- "Why does my Account Before-Save Flow throw a null pointer on the Decision node?"
- "Flow: Order Notification fails on Send Email Action with UNHANDLED_FAULT"
- "How do I add a fault path to prevent this error?"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| Building a new Flow from scratch | `generating-flow` (sf-skills) or MCP pipeline |
| Static review of Flow configuration and best practices | `salesforce-flow-automation-review-skill` |
| Deploying a fixed Flow to another org | `salesforce-deployment-validator-skill` |
| Apex exception inside a Flow-invoked Apex action | `salesforce-apex-log-analyzer-skill` |

---
