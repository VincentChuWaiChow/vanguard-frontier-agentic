# Workflow and Required Context

Load when: gathering context or generating a script step by step.

## Required Context to Gather First

Before generating any bulk script, confirm:

1. **Operation type** — update, upsert, merge/deduplicate, or soft-delete.
   Never hard-delete (T3 prohibited).
2. **Target object** — standard (`Account`, `Opportunity`, `Contact`, `Lead`)
   or custom (`Custom_Object__c`).
3. **Filter criteria** — which records should be affected? Be specific
   (date range, owner, status field value, etc.)
4. **Volume estimate** — approximately how many records? Determines batching
   strategy (Apex batch classes vs. one-shot anonymous Apex).
5. **Key field for targeting** — what uniquely identifies the records?
   (Owner Id, Status, Age, External ID)
6. **Rollback plan** — has the user confirmed they have a backup or can
   use the Recycle Bin? Field History Tracking status?
7. **Sandbox first** — confirm the user will run in sandbox before
   production. Explicit warning required for production-bound scripts.
8. **Audit logging requirement** — should the script log changes to a
   custom audit object?

If any critical context is missing for the specific operation, ask before
generating.

## Step 1 — Classify the operation and select the right template

| Operation | Recommended approach |
|---|---|
| Owner reassignment (< 10k records) | Anonymous Apex with Database.update + allOrNone=false |
| Owner reassignment (> 10k records) | Apex Batch class |
| Mass field update (< 10k records) | Anonymous Apex OR Data Loader Update |
| Mass field update (> 10k records) | Data Loader Update with CSV OR Apex Batch |
| Deduplication / merge | Anonymous Apex using Database.merge (limit 3 records per merge call) |
| Bulk close stale records | Anonymous Apex with date filter and Database.update |
| Contact deactivation | Anonymous Apex (no delete — soft-deactivate via HasOptedOutOfEmail and custom status field) |
| Lead conversion | Anonymous Apex using Database.convertLead |

## Step 2 — Generate the backup strategy

Before generating the execution script, generate the backup query:

```apex
// Backup: export records before modification
List<Opportunity> backupRecords = [
    SELECT Id, OwnerId, StageName, CloseDate, Amount
    FROM Opportunity
    WHERE <your_filter>
    LIMIT 10000
];
// Export this list to CSV before running the update script
System.debug(JSON.serialize(backupRecords));
```

Include a Data Loader SELECT template to export the affected records
before modification.

## Step 3 — Generate the Apex script with safety patterns

Apply these mandatory patterns in every Apex script:
- Chunk records into batches of 200 (Apex DML limit)
- Use `Database.update(records, false)` (allOrNone=false for partial success)
- Collect and log errors from `Database.SaveResult[]`
- Do not perform DML inside loops
- Use governor-limit-safe chunking for large volumes

## Step 4 — Add audit logging

For every script that mutates records, add an audit log:

```apex
// Audit log pattern
List<Bulk_Op_Log__c> auditEntries = new List<Bulk_Op_Log__c>;
for (Database.SaveResult sr : results) {
    if (!sr.isSuccess) {
        auditEntries.add(new Bulk_Op_Log__c(
            Operation__c = 'MassOwnerReassign',
            Record_Id__c = sr.getId,
            Error_Message__c = sr.getErrors[0].getMessage,
            Timestamp__c = DateTime.now
        ));
    }
}
if (!auditEntries.isEmpty) {
    Database.insert(auditEntries, false);
}
```

## Step 5 — Generate Data Loader template if requested

Produce a Data Loader–ready CSV header row and example data row for the
operation. Include the `Id` column and the fields being updated.

## Step 6 — Emit structured output with T2/T3 caveats

Include explicit execution pathway guidance in the output.

---
