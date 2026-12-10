# Triggers, Delegation and Handoff

Load when: deciding ownership, delegating, or handing off a generated script.

- "Generate a deduplication script using the MergeOpportunities pattern"
- "Write a batch script to deactivate inactive Contacts"
- "Build a lead conversion script for marketing-qualified leads"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| Single record lookup or spot update | `salesforce-soql-explorer-skill` → handoff |
| Permanent hard-delete of records | T3 prohibited — route to `salesforce-live-guard-agent` |
| Schema changes (add/remove fields) | `salesforce-metadata-fetcher-skill` |
| Sandbox dry-run execution of generated scripts | `salesforce-deployment-validator-skill` |
| Production approval for execution | `salesforce-live-guard-agent` |
| Field mapping for migration CSV | `salesforce-field-mapping-skill` |

## Handoff Rules

| Situation | Hand off to |
|---|---|
| Sandbox dry-run execution | `salesforce-deployment-validator-skill` |
| Production approval for execution | `salesforce-live-guard-agent` |
| Field mapping for the CSV template | `salesforce-field-mapping-skill` |
| Query to identify target records first | `salesforce-soql-explorer-skill` |
| Apex code review before execution | `salesforce-apex-lwc-code-review-skill` |
