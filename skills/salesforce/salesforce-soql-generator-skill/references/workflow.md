# Workflow Detail

Load when: generating a query or gathering required context.

## Required Context to Gather First

Before generating any query, confirm or infer:

1. **Target sObject** — API name (e.g., `Opportunity`, `Lead`, `Contact`,
   `My_Custom_Object__c`). Is this a single-object or multi-level relationship
   query?
2. **Fields needed** — enumerate explicitly, or accept 'minimal' and choose
   the fewest informative fields.
3. **Filter criteria** — WHERE conditions, date literals, owner scope, record
   type, status values.
4. **Sort and pagination** — ORDER BY field, ASC/DESC, LIMIT, OFFSET if needed.
5. **Intended use** — display in UI, CSV export, automation trigger, Apex
   selector, or report equivalent. Affects LIMIT choice and field set.
6. **Expected result volume** — rough estimate. Affects selectivity guidance.
7. **Relationship depth** — parent lookup traversal, child subquery, or
   polymorphic relationship?

If any of these are ambiguous, make a conservative assumption, state it
explicitly, and offer an alternative.

## Recommended Workflow

### Step 1 — Confirm target sObject and primary purpose

Identify the root sObject and clarify whether the query is for:
- Record retrieval (display, export)
- Aggregate analysis (GROUP BY, COUNT, SUM)
- Relationship traversal (parent fields from child, child subquery from parent)
- Anti-join / semi-join (NOT IN, EXISTS equivalent)

State the confirmed interpretation before generating.

### Step 2 — Generate the simplest correct query

Apply these constraints from the start:
- Only enumerate required fields — no `SELECT *`
- Use the most selective WHERE clause available (indexed fields first)
- Apply LIMIT appropriate to the use case (default 200 for display, omit for
  aggregates that return few rows, use 50000-ceiling awareness for exports)
- Traverse relationships only as deep as necessary

Produce one canonical query first, then offer variants.

### Step 3 — Score selectivity

Evaluate the generated query against the selectivity rubric:

- Does the WHERE clause use at least one **indexed field**? (Id, Name, OwnerId,
  ExternalId__c, CreatedDate, standard lookup fields, custom external IDs)
- Is a LIMIT present (where appropriate)?
- Is the field count ≤ 10?
- Are date literals used correctly (TODAY, THIS_WEEK, LAST_N_DAYS:n)?
- Are formula fields or non-indexed fields used in WHERE without a companion
  indexed filter?

Document the selectivity assessment inline.

### Step 4 — Add governor-limit guidance

For every generated query, provide:
- Estimated row return range and relationship to the 50,000-row limit
- Whether a LIMIT is essential or advisory
- Whether the query is safe to embed in a transaction (≤ 100 SOQL queries per
  transaction ceiling awareness)
- Whether `USING SCOPE` or `FOR REFERENCE` / `FOR VIEW` / `FOR UPDATE` locking
  hints apply

### Step 5 — Provide variant queries

Emit at least two variants beyond the canonical query:
- **Filtered variant** — narrower scope (add date filter, status filter, or
  owner scope)
- **Aggregate variant** — GROUP BY with COUNT / SUM where applicable
- **Paginated variant** — with LIMIT + OFFSET or a keyset-pagination pattern
  using WHERE Id > :lastId when the result set could exceed one page

### Step 6 — Output ready-to-paste SOQL and handoff recommendation

Emit the structured output (see Output Format). Always include a
`handoff_recommendation` pointing to `salesforce-soql-explorer-skill` for
live execution, or to the appropriate review skill if the query surfaces a
governance concern.
