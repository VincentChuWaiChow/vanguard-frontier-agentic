# Workflow and Required Context

Load when: gathering context or generating a test class step by step.

## Required Context to Gather First

Before generating, confirm:

1. **Class under test** — the production Apex class name and its purpose
2. **Class type** — service, selector, domain, batch, queueable, schedulable, invocable, REST resource, trigger
3. **SObjects involved** — what objects the production class creates, reads, or updates
4. **TestDataFactory availability** — does the project already have a TestDataFactory class?
   If yes, use it. If no, scaffold a minimal factory or factory pattern.
5. **Key behaviors to test** — what are the main positive paths, exception paths, and
   governor-limit edge cases?
6. **API version** — default `62.0` minimum

If the user provides the production class source, read it to infer what test scenarios
are needed. If not, ask for the class name and its purpose.

## Step 1 — Read the production class (if available)

Use `Read` or `Grep` to locate the class under test. Identify:
- Public methods that need coverage
- Exception paths (try/catch blocks, explicit throws)
- DML operations that need TestDataFactory data
- Async paths (Queueable, Batch, Schedulable enqueue/execute calls)
- callout paths (HTTP callout mocks needed?)

## Step 2 — Design test structure

Map each method to test scenarios using the three-path model:

| Path | What to test |
|---|---|
| **Positive** | Happy path with valid data; asserts on expected outcome |
| **Negative** | Invalid input, missing required data, exception thrown; asserts on expected error |
| **Bulk** | 200+ record insert/update/delete; asserts governor-limit safety |

## Step 3 — Plan TestDataFactory usage

Consult `references/test-data-factory.md`. If a project factory exists, extend it.
If not, scaffold factory methods as static helpers in the test class or a companion
`TestDataFactory` class.

## Step 4 — Author the test class

Follow all hard-stop constraints (see Rules section). Generate:
- `@isTest` class declaration with `private` access
- `@TestSetup` for shared data (when multiple methods need the same records)
- Separate `@isTest` methods for each positive, negative, and bulk scenario
- `Test.startTest` / `Test.stopTest` wrapping all async enqueue or execute calls
- `Assert` class usage throughout (never bare `System.assert`)
- No `SeeAllData=true` unless explicitly required by an external tool pattern

## Step 5 — Generate metadata XML

Produce `{ClassName}Test.cls-meta.xml` with correct `apiVersion` and `status: Active`.

## Step 6 — Score against the quality rubric

Run the 100-point rubric (see below). If score is below 80, revise before presenting.

## Step 7 — Recommend test runner pairing

Always end with an explicit recommendation to execute the tests using
`salesforce-apex-test-runner-skill`, noting the test class name and expected coverage.
