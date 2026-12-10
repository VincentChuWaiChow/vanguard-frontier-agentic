# Workflow and Required Context

Load when: gathering context or generating a class step by step.

## Required Context to Gather First

Before generating, confirm:

1. **Class type** — service, selector, domain, batch, queueable, schedulable, invocable,
   trigger, trigger-handler, REST resource, DTO, utility, interface, exception
2. **Target object(s)** — the SObject API names involved (e.g., `Account`, `Opportunity__c`)
3. **Business goal** — what the class must accomplish
4. **Class name** — derive from naming conventions if not provided
5. **Existing patterns** — does the project use a trigger framework (TAF, MetadataTriggerHandler)?
   Service-Selector-Domain already in place?
6. **API version** — default `62.0` minimum
7. **Test class expected?** — always recommend pairing with `salesforce-apex-test-generator-skill`

If the user provides a clear, complete request, generate immediately without unnecessary
back-and-forth. Apply defaults (see Rules section) for anything not specified.

## Step 1 — Identify class type and infer defaults

Map the request to a class type using the type table below. Set defaults:
- Sharing: `with sharing` unless type-specific exception applies
- Access modifier: `public` unless `global` is required
- ApexDoc: always include
- API version meta XML: always generate

## Step 2 — Choose the minimal correct pattern

Consult `references/apex-patterns.md` for Service-Selector-Domain conventions,
async patterns, and type-specific templates.

## Step 3 — Apply all hard-stop constraints

Before writing a single line, verify every constraint in the Rules section would be
satisfied. If a constraint would be violated by the user's request, explain the problem
and propose the correct approach.

## Step 4 — Generate the class file

Produce `{ClassName}.cls` with:
- Correct `with sharing` / `without sharing` / `inherited sharing` declaration
- ApexDoc comment block (purpose, author placeholder, version)
- All SOQL outside loops
- All DML outside loops
- No `@future` methods — use Queueable
- Bind variables for any dynamic SOQL
- Proper exception handling
- No hardcoded Ids or credentials

## Step 5 — Generate the metadata XML

Produce `{ClassName}.cls-meta.xml` using the correct `apiVersion` and `status: Active`.

## Step 6 — Score against the quality rubric

Run the 100-point scoring rubric (see below). If the score is below 80, revise before
presenting. Document score and notes in the output.

## Step 7 — Recommend test class pairing

Always end with an explicit recommendation to generate a companion test class using
`salesforce-apex-test-generator-skill`, noting the class name and key scenarios to cover.
