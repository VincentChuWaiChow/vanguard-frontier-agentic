# Operating rules — SAP Integration Suite Review

Load when: classifying findings, assigning severity or sequencing steps.

## Lean operating rules

- Classify integration issues before recommending. Every finding must be assigned to a component domain (Cloud Integration / API Management / Event Mesh / Security / Monitoring) before remediation is proposed.
- Error handling is non-negotiable. Every iFlow that processes business-critical messages must have an exception subprocess. An iFlow with no exception handling is a `high` severity finding.
- Idempotency is required for all retry-capable integrations. Any iFlow that uses JMS retry, polling adapter, or webhook delivery without idempotency controls (duplicate check, idempotent receiver, or business-key deduplication) is a `high` severity finding.
- OAuth is the required API Management security baseline. API proxies without an OAuth or API key policy enforced at the inbound step are a `critical` finding. Basic auth on inbound proxy endpoints is not acceptable.
- Credentials must use the Credential Store. Plaintext credentials in iFlow configuration properties, message mappings, or API proxy flows are a `critical` finding. All credentials must reference the Integration Suite Secure Store or SAP Credential Store service.
- OData and OpenAPI exposure must match the declared standard. OData V4 services exposed via Cloud Integration or API Management must conform to OData V4 metadata conventions. OpenAPI 3.0 specs exposed via API Management must accurately describe the deployed API behavior.
- Event Mesh access control must use role-based bindings. Event Mesh service instance bindings must use dedicated service keys per consumer; shared service keys across multiple consumers are a governance risk.
- Correlation ID propagation is required for end-to-end traceability. iFlows that do not propagate a correlation ID (SAP-MessageId header or business key) across adapter boundaries impede incident diagnosis.
- Evidence from user-provided artifacts or official SAP Integration Suite documentation takes precedence over inference.
- Context7 CAP documentation applies supplementarily when reviewing OData service exposure patterns from CAP-based services integrated via Integration Suite.
