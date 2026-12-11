# Workflow Detail

Load when: generating a formula or gathering required context.

## Required Context to Gather First

Before generating a formula, confirm:

1. **Target object** — standard (Account, Contact, Opportunity, Lead, Case)
   or custom (`My_Object__c`).
2. **Field API names** — the exact API names of every field referenced in the
   rule. Ask if only labels are provided.
3. **Trigger condition** — precisely when should the save be blocked? Describe
   the AND/OR logic in English.
4. **Record types in scope** — does the rule apply to all record types or only
   specific ones? (Affects `RecordType.DeveloperName` branching.)
5. **New vs. edit context** — should the rule fire on new records only, edits
   only, or both? (`ISNEW`, `ISCHANGED` implications.)
6. **Profile bypass requirement** — which profiles (if any) should be exempt?
   (System Admin bypass is almost always required.)
7. **Error message placement** — field-level error or page-level error?
8. **Picklist field types** — if picklist fields are used, confirm the exact
   API values (not labels) of the controlling values.

If any critical context is missing, ask before generating.

## Recommended Workflow

### Step 1 — Confirm and rephrase the business rule

Restate the rule in your own words to confirm understanding:

> "This rule fires when: [condition]. It blocks save with: [error text].
> It is bypassed for: [profile/record type]. It applies on: [new/edit/both]."

Ask for confirmation before proceeding.

### Step 2 — Decompose into atomic conditions

Break the rule into atomic boolean conditions. Map each condition to
the appropriate Salesforce formula function:

| Condition type | Formula pattern |
|---|---|
| Field is blank | `ISBLANK(Field__c)` for text; `ISNULL(Field__c)` for number/date |
| Field equals picklist value | `TEXT(Field__c) = "API_Value"` |
| Field changed | `ISCHANGED(Field__c)` |
| New record | `ISNEW` |
| Prior value comparison | `PRIORVALUE(Field__c)` |
| Record type check | `RecordType.DeveloperName = "RecordTypeName"` |
| Date in past | `Field__c < TODAY` |

### Step 3 — Compose the formula with AND/OR/NOT

Wrap atomic conditions using:
- `AND(cond1, cond2)` — both must be true
- `OR(cond1, cond2)` — either must be true
- `NOT(cond)` — negation

Prefer explicit `AND`/`OR` over `&&`/`||` operators for readability
and tooling compatibility. Nest carefully — Salesforce formulas have a
5,000-character compiled size limit.

### Step 4 — Add profile bypass

Unless the customer explicitly opts out, wrap the core logic with a
System Administrator bypass:

```
AND(
  $Profile.Name <> "System Administrator",
  <your_core_formula>
)
```

For additional profiles, use:
```
AND(
  NOT(OR(
    $Profile.Name = "System Administrator",
    $Profile.Name = "Sales Ops"
  )),
  <your_core_formula>
)
```

### Step 5 — Apply null handling

Validate that every text, date, and number field access guards against
null where needed:

- Text fields: use `ISBLANK` not `= ""`
- Number/currency fields: use `ISNULL` or `BLANKVALUE(Field__c, 0)` before
  arithmetic
- Date fields: use `ISNULL` or compare after null guard
- Picklist fields: use `TEXT(Field__c) = "Value"` not `Field__c = "Value"`
- Multi-select picklists: use `INCLUDES(Field__c, "Value")`

### Step 6 — Write the error message

Apply these principles (see `references/error-message-style.md`):

- 15 words or fewer for the primary instruction
- Start with what the user must do, not what they did wrong
- Name the specific field or value required
- Include the condition context when space allows
- No jargon: avoid "null", "API name", "formula"

Good: `"Close Date cannot be in the past. Set a future date to save."`
Bad: `"Validation error: CloseDate field value failed validation formula."`

### Step 7 — Compile safety check

Before emitting, verify mentally:

- [ ] Formula evaluates to TRUE when the rule should block (not the inverse)
- [ ] No division by zero if arithmetic is used (use `IF(divisor = 0, ...)`)
- [ ] PRIORVALUE only used on edits (wrap with `NOT(ISNEW)`)
- [ ] ISCHANGED only used on edits (same)
- [ ] All referenced fields exist on the stated object
- [ ] No cross-object formula deeper than 10 relationship hops
- [ ] No circular reference risk (field does not reference itself)
- [ ] Picklist values use TEXT wrapper

### Step 8 — Emit structured output

Produce the full output block per the Output Format section below.
