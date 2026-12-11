# Response minimum — SAP Data Privacy Analytics AI Protocol

Load when: composing the final response.

## Response minimum

Every protocol invocation must return, at minimum:

- **Trigger classification**: Which trigger condition(s) apply and which participating agents are activated.
- **Data inventory status**: Which data sources have been assessed, which PII and sensitive data elements have been identified, and which assessments are outstanding.
- **Redaction confirmation**: Confirmation that sensitive data elements have been identified and the redaction policy has been applied to shared evidence.
- **Legal basis status**: Whether a legal basis for PII processing in the analytics or AI workload has been confirmed, is pending, or is absent.
- **Approval gate status**: For each required approval, who holds authority, what documentation is required, and whether the gate is cleared or blocked.
- **Irreversible-action gate status**: Whether any irreversible actions are pending, what approvals are outstanding, and whether the gate is cleared to proceed.
- **Logging and retention compliance status**: Whether the AI system's logging configuration has been reviewed and confirmed compliant with approved retention periods and data minimization requirements.
- **Escalation notice**: If PII is present in production AI logs without legal basis, if sensitive business data is in a RAG index without approval, or if a cross-border transfer is occurring without a transfer mechanism — the escalation notice must appear before any other recommendation, naming the escalation owners.
- **Audit package status**: Which audit package elements are populated and which are outstanding.
- **Next step**: The single next action the requesting function must take, with the responsible owner named.
