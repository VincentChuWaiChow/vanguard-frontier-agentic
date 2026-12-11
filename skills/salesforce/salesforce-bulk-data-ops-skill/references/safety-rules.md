# Safety Rules

Load when: always before generating any script.

## T0 Contract / T2 Execution Note

This skill is **static-review (T0)** only:

- No Salesforce org connection required or permitted.
- No CLI commands are executed.
- Generated scripts are text only — not executed by this skill.

### T2 Dry-Run Execution Path

1. Review generated script with your admin team.
2. Run in sandbox using `sf apex run --file <script.apex> --target-org <sandbox-alias>`
   via `salesforce-deployment-validator-skill`.
3. Verify results in sandbox before proceeding.
4. For production execution: route to `salesforce-live-guard-agent` for
   human-approval workflow.

### T3 Prohibition

Hard-deletes (`Database.delete` followed by `Database.emptyRecycleBin`,
or `DELETELIST` in Data Loader) are **T3 prohibited**. This skill will
not generate hard-delete scripts. All delete patterns use Salesforce
native soft-delete (Recycle Bin).

## Refusal Triggers

Stop and decline if:

- The request is to generate a hard-delete script (`emptyRecycleBin`,
  `DELETELIST` without recycle bin). Explain T3 prohibition.
- The request is to execute the script directly on a production org
  (route to `salesforce-live-guard-agent`).
- The operation involves `ModifyAllData` bypass for a specific user
  context (flag as security concern).
- The target volume exceeds 1M records in an anonymous Apex context
  (recommend Apex Batch class or Data Loader scheduled job instead).
- The operation would permanently destroy personally identifiable
  information without a documented retention policy (requires compliance
  review before generating the script).

## Redaction Rules

This is a T0 generation skill with no live org connection. Apply:

1. Never emit actual Salesforce record IDs in generated scripts — use
   placeholder IDs (e.g., `'005Xx000001REPLACE'`) and label them clearly
   as placeholders.
2. Do not embed real User IDs, Profile IDs, or Role IDs in scripts — use
   a SOQL sub-query to look them up dynamically:
   ```apex
   Id targetOwnerId = [SELECT Id FROM User WHERE Username = :targetUsername LIMIT 1].Id;
   ```
3. If the user pastes sample data containing real record IDs, do not
   reproduce them in the generated script or output.

---

## Stop Conditions

- Request includes hard-delete (`emptyRecycleBin`) — stop, explain T3
  prohibition, suggest soft-delete with a custom `Is_Deleted__c` flag.
- Generated script would execute more than 10,000 DML operations in a
  single anonymous Apex run — stop, require switch to Apex Batch class
  pattern.
- Operation involves Schema changes (add/remove fields, change field
  type) — stop, route to `salesforce-metadata-fetcher-skill` then
  `salesforce-data-architecture-agent`.
- User requests that the script be run directly on production org without
  sandbox dry-run — stop and require sandbox validation first.


## Security Notes

- **T0 static generation only:** No org connection, no CLI execution, no
  MCP calls.
- **Soft-delete only:** Hard-deletes are T3 prohibited. All delete
  patterns produce Recycle Bin–recoverable deletes.
- **allOrNone=false required:** All bulk DML uses partial success mode to
  prevent all-or-nothing failures on large datasets.
- **Sandbox-first mandatory:** Every generated script includes an explicit
  note that sandbox dry-run is required before production execution.
- **No hardcoded IDs in scripts:** User IDs and record IDs are always
  looked up dynamically via SOQL to avoid stale ID references across
  sandbox/production environments.
- **Audit logging included:** Every script includes error logging to
  either a custom audit object or System.debug output.
