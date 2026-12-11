# Minimum Payload and Workflow

Load when: starting a review or checking required inputs.

## Minimum payload (required inputs)
- One or more sanitized metadata exports: object XML, field definitions,
  layout XML, profile XML, permission set XML, sharing rule XML, or equivalent.
- Metadata type(s) being reviewed.
- Context: release context, org type (production/sandbox placeholder), business use case.

## Workflow
1. **Object and field review**
   - Identify fields with zero or low usage indicators (no referenced automation, no layout placement).
   - Flag fields with hardcoded IDs in default values or formula expressions.
   - Flag objects with excessive custom field counts (> configurable threshold).
   - Identify deprecated field types (Text Area vs Rich Text Area misuse, currency without multi-currency awareness).
   - Flag custom objects that duplicate standard object functionality.

2. **Layout review**
   - Page layouts: flag layouts with > configurable threshold components; flag required fields not aligned with business process.
   - Lightning record pages
: flag components using hardcoded record IDs or hardcoded URLs.
   - Flag layouts assigned to no profiles or permission sets (orphaned).

3. **Profile and permission set review**
   - Flag profiles with excessive object permissions (Create/Edit/Delete/ViewAll/ModifyAll on sensitive objects).
   - Flag permission sets with duplicate coverage of profile permissions (redundant grants).
   - Flag permission sets with no assignees (orphaned).
   - Flag profiles granting API access without IP restrictions.

4. **Sharing rule review**
   - Identify sharing rules that effectively expose all records to a broad group.
   - Flag criteria-based sharing rules with conditions that evaluate to always-true.
   - Flag sharing rules on objects with OWD = Public Read/Write (redundant).

5. **Deprecated metadata types**
   - Flag use of: workflow rules, Process Builder
(deprecated),
     legacy assignment rules (where Flow equivalent exists), Visualforce pages in Lightning context
     without Lightning migration plan.

6. **Hardcoded ID detection**
   - Flag any string matching Salesforce ID patterns (15- or 18-character alphanumeric) in:
     field defaults, formula fields, validation rule expressions, layout XML.

## Evidence requirements
- Sanitized metadata XML or equivalent export; no credentials, session tokens, or customer data.
- If metadata contains what appears to be record-level data (not schema), decline and ask for schema-only.
