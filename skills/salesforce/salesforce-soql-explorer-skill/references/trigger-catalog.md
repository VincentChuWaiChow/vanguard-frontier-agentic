# Trigger Catalog and Delegation Routing

Load when: the request may belong to another skill or the full ownership list is needed.

- "Count open Cases by priority for the service team"
- "Verify the field value changed after yesterday's data load"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| User pastes metadata XML or deployment export for review | `salesforce-metadata-review-skill` |
| Schema or field definitions needed without record values | `salesforce-metadata-fetcher-skill` |
| Request requires INSERT, UPDATE, DELETE, MERGE, or UPSERT | T3 — requires human approval via `salesforce-live-guard-agent` |
| Large-volume export (> 2,000 records) or scheduled batch | `salesforce-bulk-data-ops-skill` |
| Static code review of a `.soql` file or Apex selector | `querying-soql` (sf-skills) |
| A change proposal emerges from findings | Escalate to `salesforce-live-guard-agent` |
| Permission topology findings surface | Hand off to `salesforce-permission-model-review-skill` |
