# Required Context

Load when: gathering inputs before mapping.

## Required Context to Gather First

Before generating a mapping, confirm:

1. **Target Salesforce object** — standard (Contact, Lead, Account,
   Opportunity, Case) or custom (`Custom_Object__c`).
2. **Source system** — HubSpot, Pipedrive, Salesforce Classic, Excel/CSV
   export, Marketo, or other. Source system determines default field label
   conventions.
3. **Column header list** — the complete list of CSV/spreadsheet column
   headers, either as a comma-separated list or pasted table.
4. **Custom fields in scope** — list any known custom fields on the target
   object that may receive data (e.g., `HubSpot_Contact_ID__c`).
5. **Operation type** — insert, update, or upsert. Affects whether `Id` or
   an external ID field is required in the mapping.
6. **External ID field** — for upsert: which field is the external ID key?
   (e.g., `HubSpot_Contact_ID__c`, `Email`)
7. **Multi-value fields** — any source columns that contain comma-separated
   multi-values intended for multi-select picklists.

If the column header list is not provided, ask before proceeding.

---
