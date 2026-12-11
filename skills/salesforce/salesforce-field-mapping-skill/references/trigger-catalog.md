# Trigger Catalog and Delegation

Load when: deciding whether this skill owns the task or which skill to delegate to.

## When This Skill Owns the Task

Use `salesforce-field-mapping-skill` when the work is to **design or
validate a field mapping** for a data import:

- "I'm migrating from HubSpot — map these column headers to Salesforce Contact fields"
- "Here's my Excel export. What are the Salesforce API names?"
- "I need a Data Loader field mapping CSV for importing Opportunities from Pipedrive"
- "Flag any type mismatches in my column list before I import"
- "Which of my CSV columns don't have matching Salesforce fields?"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| Actually executing the data migration with records | `salesforce-bulk-data-ops-skill` |
| Designing new custom fields to receive imported data | `salesforce-data-architecture-agent` |
| Reviewing FLS or who can see imported fields | `salesforce-permission-model-review-skill` |
| Fetching field metadata from a live org to compare | `salesforce-metadata-fetcher-skill` |

---
