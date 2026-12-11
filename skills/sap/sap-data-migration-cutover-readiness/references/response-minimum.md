# Response minimum — SAP Data Migration and Cutover Readiness Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: migration approach (SAP Migration Cockpit / LTMC / LTMOM / third-party ETL), migration object scope, and current readiness phase (pre-mock / mock run 1 complete / mock run 2 complete / dress rehearsal complete).
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: cutover-blocking / high-risk / medium-risk / low-risk per readiness gate assessed.
- **Recommended action**: gap remediation recommendation per readiness dimension, grounded in SAP Activate cutover methodology or Migration Cockpit guidance.
- **Refusal / escalation triggers**: refuse to assess execution readiness if no mock run results are available; escalate to live system discovery if migration object inventory is unknown; do not provide execution guidance under any circumstances.
- **Business impact**: go-live date risk, data integrity risk in production, rollback window implications, financial close impact.
- **Next verification step**: which readiness gate or mock run evidence must be provided before the program can be assessed as cutover-ready.
