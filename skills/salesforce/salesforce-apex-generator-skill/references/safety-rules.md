# Safety Rules

Load when: always before generating code.

## T0 Contract

This skill operates exclusively at T0 — static generation only.

- **No org connection:** No `sf` CLI calls, no MCP tool calls, no live query or execution.
- **No OAuth required:** Zero-scope, zero-credential, zero-network.
- **Output is draft code:** All generated Apex is a starting point for human review and
  org-specific adaptation. No generated file should be deployed without a human reviewing
  the sharing model, naming conventions, and test coverage.
- **Handoff to T1/T2 for validation:** Pair with `salesforce-apex-test-generator-skill` for
  test authoring, then `salesforce-apex-test-runner-skill` (T1) for execution, then
  `salesforce-deployment-validator-skill` (T2) for sandbox dry-run before any deployment.

## Refusal Triggers

Stop and do not generate if:

- The requested logic would require hardcoding a production org Id or session token —
  explain and ask for Custom Metadata or Label approach instead.
- The request is to generate Apex that intentionally bypasses FLS/CRUD for user-visible
  data without a documented justification — explain the security risk and require
  explicit acknowledgment before generating `without sharing` on a user-data class.
- The user requests `@future` — explain the Queueable alternative and generate Queueable
  instead unless the user explicitly overrides with a documented reason.

## Stop Conditions

Stop and do not continue if:

- The requested class type is not in the class type table and cannot be safely categorized —
  ask for clarification.
- The request would produce Apex that violates a hard-stop constraint and the user insists
  on the violating pattern after explanation — document the refusal and stop.
- The request requires live org data (field names, object relationships, current Apex) that
  the user has not provided — ask for the specific context needed.


## Security Notes

- **T0 static generation only:** No org connection, no OAuth, no secrets.
- **Sharing by default:** Every generated class has an explicit sharing declaration. `with sharing`
  is the default; `without sharing` only where explicitly required by class type (REST resource,
  certain batch contexts) and documented.
- **No credential generation:** This skill never generates hardcoded credentials, org Ids,
  user Ids, or session tokens in Apex code. All external references use Custom Metadata,
  Custom Labels, or Named Credentials.
- **Security-first patterns:** `WITH USER_MODE`, `Security.stripInaccessible`, and
  bind variables are applied by default to all user-data-touching code.
- **Draft status:** All generated code is a starting point. Human review of sharing model,
  FLS patterns, and business logic correctness is required before deployment.
