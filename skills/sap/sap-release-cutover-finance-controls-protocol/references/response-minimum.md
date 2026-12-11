# Response minimum — SAP Release Cutover Finance Controls Protocol

Load when: composing the final response.

## Response minimum

Every protocol invocation must return, at minimum:

- **Trigger classification**: Which trigger condition(s) apply and which participating agents are activated.
- **Transport and scope inventory**: Transports or cutover scope items assessed, financial impact classification per item, and collision analysis status.
- **Go/no-go posture**: Current go/no-go assessment based on available evidence, with blocking conditions listed explicitly.
- **Financial controls gate status**: Whether Finance Controls assessment is complete, pending, or flagged with a blocking finding.
- **Rollback plan status**: Whether a pre-approved rollback plan exists for each high-risk or period-sensitive item in scope.
- **Approval gate status**: For each required approval, primary authority, documentation status (present / outstanding), and gate status (cleared / blocked).
- **Irreversible-action gate status**: Whether any irreversible actions are pending, approval status, and whether the gate is cleared or blocked.
- **Escalation notice**: If a financial configuration import is pending during a freeze without required approvals, if a revenue recognition or inventory valuation impact is identified, or if a SOX IT general control failure is detected — the escalation notice must appear before any other recommendation, naming the escalation owners.
- **Audit package status**: Which audit package elements are populated and which are outstanding.
- **Next step**: The single next action the requesting function must take, with the responsible owner named.
