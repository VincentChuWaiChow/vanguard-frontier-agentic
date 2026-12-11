# Response minimum — SAP Testing and Quality Gate Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: testing program scope (transformation phase, system types in scope, test types planned), automation maturity (no automation / partial / regression-ready), and quality gate posture (entry and exit criteria defined / partially defined / absent).
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: quality-gate-blocking / high / medium / low per assessment dimension.
- **Recommended action**: specific quality gate control per finding (define measurable exit criteria, add test cases for high-risk process, configure Tricentis automation for regression suite, implement test data masking, create defect governance checkpoint, etc.), grounded in SAP Cloud ALM documentation or SAP Activate testing methodology.
- **Refusal / escalation triggers**: refuse to assess phase readiness if no test execution results or defect status data have been provided; do not provide test execution guidance under any circumstances; escalate to compliance review if unmasked production data is confirmed in a lower environment.
- **Business impact**: go-live date risk from insufficient test coverage, defect leakage into production, regression risk from insufficient automation, data privacy compliance exposure from unmasked test data.
- **Next verification step**: which test phase evidence or defect status data must be provided before the quality gate can be assessed as met.
