# Workflow

Load when: performing the review steps in detail.

## Workflow

### 1. Recursion detection
- Identify flows that update the same object that triggered them.
- Check for recursion prevention mechanisms: `$Flow.CurrentStage`, custom boolean
  field as recursion guard, or explicit entry condition excluding re-triggered records.
- Flag flows that could recursively fire without a guard.

### 2. Bypass flags
- Flag flows that check custom bypass permissions or hierarchy settings to skip
  execution (e.g., `Bypass_All_Flows__c` custom field or permission set bypass).
- Determine whether bypass is documented, scoped, and auditable.
- Flag ungoverned bypass: bypass that has no associated approval process or
  documentation.

### 3. Null handling
- Review Decision elements for null-check branches.
- Flag formulas or conditions that will throw errors on null values.
- Flag flows that access lookup fields without a null guard on the lookup itself.
- Flag `Get Records` elements whose output is used without a null check after
  the element.

### 4. Fault paths
- Verify that every element that can fail (DML, invocable actions, callouts,
  platform events) has a connected Fault path.
- Flag flows where a Fault path is missing entirely.
- Flag Fault paths that silently swallow errors (no logging, no notification).

### 5. Before-save vs after-save misuse
- Record-triggered flows operating before-save: flag if they make DML operations
  (not allowed in before-save context).
- Record-triggered flows operating after-save: flag if they could be moved to
  before-save for efficiency (field updates only, no related-record operations).
- Flag after-save flows that cause cascading DML triggering Apex triggers.

### 6. Hardcoded recipients and IDs
- Flag hardcoded email addresses in Send Email elements.
- Flag hardcoded user IDs or group IDs in assignment or notification elements.
- Recommend: Custom Metadata, Custom Labels, or hierarchy settings instead.

### 7. Mixed automation on same object
- Identify if Process Builder
(deprecated),
  Apex triggers, and Flows are all active on the same object.
- Flag execution order risks: trigger order between Apex and Flows is not always
  deterministic; flag if both Fire at the same DML moment.
- Recommend: migration plan to consolidate to a single automation layer.

### 8. Approval process review
- Flag approval processes without email templates (hardcoded notification text).
- Flag approval processes where the final approver is a specific user ID.
- Flag approval processes with no rejection branch behavior defined.
- Flag approval processes on objects also governed by Flow with duplicate logic.

### 9. Validation rule review
- Flag validation rules with no descriptive error message.
- Flag validation rules that reference fields not on the current object without
  a VLOOKUP — this can cause silent failures.
- Flag validation rules that fire on all events when they should be
  conditioned on specific record types or entry points.
