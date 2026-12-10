# Review Workflow

Load when: performing the eight-area review.

## 1. SOQL inside loops
- Scan for SOQL queries (`[SELECT ... FROM ...]`) inside `for` loops,
  `while` loops, or recursive method calls.
- Flag every SOQL-in-loop occurrence as a governor-limit risk.
- Recommend: bulkify by collecting IDs outside the loop and running a single
  SOQL query.

## 2. DML inside loops
- Scan for DML statements (`insert`, `update`, `delete`, `upsert`, `merge`,
  `undelete`) inside loops.
- Flag every DML-in-loop occurrence.
- Recommend: collect records in a list and perform a single DML outside the loop.

## 3. Sharing enforcement
- Check every Apex class declaration for the `sharing` keyword:
  - `with sharing` — enforces the running user's sharing rules (recommended default).
  - `without sharing` — bypasses sharing; flag all usages and require documented justification.
  - `inherited sharing` — flag if used in entry-point classes where explicit control is expected.
  - No keyword — implicitly `without sharing` in most contexts; flag all missing keywords.
- Flag any class that handles PII or financial data and uses `without sharing`
  or omits the keyword.

## 4. Field-level security enforcement
- Check SOQL queries for `WITH SECURITY_ENFORCED` or `WITH USER_MODE` clause.
- Absence on queries returning PII or sensitive fields → flag as data exposure risk.
- Check for `Security.stripInaccessible` usage before accessing returned field values.
- Flag: stripping only on output but not on input (incomplete FLS enforcement).

## 5. Governor limit risk
- SOQL: flag if total distinct SOQL calls per transaction could exceed 100.
- DML: flag if total DML statements per transaction could exceed 150.
- Heap: flag large in-memory collections (Lists, Maps, Sets) that grow with record volume.
- CPU: flag complex nested loops or recursive methods without break conditions.
- Callouts: flag synchronous callouts from triggers (not allowed); flag callouts
  without timeout handling.

## 6. Test coverage patterns
- Check for test classes covering the reviewed code.
- Flag: test classes with `SeeAllData=true` (
deprecated pattern).
- Flag: test methods with no assertions (`System.assertEquals`, `System.assertNotEquals`,
  `System.assert`).
- Flag: test data that is hardcoded with real org IDs or email addresses.
- Flag: missing negative test cases for validation or error paths.

## 7. LWC security surface
- HTML template: flag dynamic `<lightning-formatted-rich-text>` or
  `innerHTML` bindings with unsanitized values (XSS risk).
- JavaScript: flag `eval`, `Function` constructor, or `dangerouslySetInnerHTML`
  equivalents.
- Wire adapters: flag wire adapters returning PII fields exposed in template
  without FLS enforcement in the backing Apex.
- Locker Service
: flag cross-namespace
  DOM access patterns that depend on bypassing Locker Service.

## 8. Async job design
- Batch Apex: flag `Database.Batchable` implementations that query without
  scope limitation; flag missing `finish` method implementations.
- Queueable: flag Queueable chains > configured depth without a termination
  condition (runaway chaining).
- Future: flag `@future(callout=true)` methods called from loops.
- Schedulable: flag scheduled classes that chain into Batch without a
  concurrency guard.
