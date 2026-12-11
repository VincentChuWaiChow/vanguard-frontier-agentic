# Trigger Catalog and Delegation Routing

Load when: the request may belong to another skill or the full ownership list is needed.

- "Require phone number when Lead Source is Outbound"
- "Prevent picklist selection of Status = Inactive if there are open Cases"

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| Reviewing or auditing existing validation rule logic | `salesforce-platform-admin-review-agent` |
| Deploying the generated formula to an org | `salesforce-deployment-validator-skill` |
| Bulk enabling/disabling many rules across objects | `salesforce-bulk-data-ops-skill` |
| Need to check what existing rules are on an object | `salesforce-metadata-fetcher-skill` |
