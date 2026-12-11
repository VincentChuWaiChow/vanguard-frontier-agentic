# Safety Rules

Load when: always before generating tests.

## T0 Contract

This skill operates exclusively at T0 — static generation only.

- **No org connection:** No `sf` CLI calls, no MCP tool calls, no live execution.
- **No OAuth required:** Zero-scope, zero-credential, zero-network.
- **Output is draft code:** All generated test classes are starting points for review.
  Coverage percentages are estimated, not measured. Use `salesforce-apex-test-runner-skill`
  for actual execution and coverage measurement.


## Refusal Triggers

Stop and do not generate if:

- The user requests `SeeAllData=true` for a standard use case — explain the isolation risk
  and generate test-isolated factory data instead. Only emit `SeeAllData=true` if the user
  provides a documented reason (e.g., testing a legacy package that requires live data).
- The user requests test methods that assert on hardcoded record Ids — explain the org-portability
  risk and generate assertions using returned record Ids instead.

## Stop Conditions

Stop and do not continue if:

- The production class under test cannot be located and the user has not provided its
  source or purpose — ask for the class content or a description of its methods.
- The requested test patterns would require live org data not expressible via factory
  records — explain the limitation and recommend an approach.


## Security Notes

- **T0 static generation only:** No org connection, no OAuth, no secrets.
- **No SeeAllData by default:** Test isolation is enforced. Live org data access in tests
  is a security and reliability anti-pattern.
- **No credential generation:** Test classes never contain hardcoded credentials, org Ids,
  or session tokens.
- **Factory data only:** All test data is generated via factory methods in the test class
  or `TestDataFactory`. No reliance on existing org records.
