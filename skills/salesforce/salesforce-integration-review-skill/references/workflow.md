# Workflow

Load when: performing the review steps in detail.

## Workflow

### 1. API choice review
- Assess whether the chosen API is appropriate for the use case:
  - REST API: appropriate for record CRUD and metadata; flag if used for
    bulk data (> configurable threshold records per batch) without Bulk API.
  - SOAP API: flag if used for new integrations (REST is preferred);
    acceptable for legacy systems.
  - Bulk API : verify serial vs parallel
    job selection; flag if used for real-time use cases requiring low latency.
  - Streaming API / Platform Events :
    verify subscriber durability; flag if subscriber does not handle replay.
  - Change Data Capture : verify object
    selection; flag if all-object CDC is enabled without consumption capacity planning.
  - External Services : verify OpenAPI
    spec version; flag if used for high-volume synchronous patterns.

### 2. Middleware position
- Assess middleware role: event broker, transformation, routing, error handling.
- Flag: point-to-point connections that bypass a middleware layer for non-trivial
  data transformation.
- Flag: middleware not present for integrations crossing security or compliance
  domains.
- MuleSoft : flag if the Anypoint
  platform is used but policies (rate limiting, IP allowlisting, threat
  protection) are not documented.

### 3. Retry and idempotency
- Verify that retry logic exists for transient failures (network timeouts,
  5xx errors).
- Flag: retry without idempotency key (can create duplicate records on retry).
- Flag: exponential backoff absent (linear retry can cause thundering herd).
- Flag: infinite retry without a dead-letter or poison-message mechanism.

### 4. Error queue design
- Verify that failed messages are routed to an error queue or dead-letter topic.
- Flag: silent failure (errors logged but no queue, no alert, no human review).
- Flag: error queue not monitored or without a defined SLA for remediation.
- Flag: failed records re-inserted without deduplication logic.

### 5. Observability
- Verify that integration events are logged (at minimum: request ID, timestamp,
  direction, status, error code).
- Flag: logging that includes PII or credentials (over-logging).
- Flag: no alerting on error rate threshold breach.
- Flag: no end-to-end tracing that correlates Salesforce event to external system.

### 6. Secret handling
- Flag: API keys, client secrets, or passwords hardcoded in Apex, Flow, or
  integration configuration.
- Verify: Named Credentials  or
  External Credentials used for all outbound callouts.
- Flag: session ID used as an API credential (session IDs expire and are
  not suitable for long-running integrations).
- Flag: client secrets stored in Custom Settings or Custom Metadata without
  encryption.

### 7. OAuth scope minimization
- Review the OAuth scopes requested by connected apps.
- Flag: `full` scope (grants all permissions; should never be used in production).
- Flag: `api` scope without specific object-level restriction where a more
  restricted scope is available.
- Flag: `refresh_token` scope on integrations that do not require long-lived access.
- Recommend: minimum-necessary scope per the integration's function.

### 8. Named credential vs direct callout
- Verify that outbound callouts use Named Credentials
  or External Credentials.
- Flag: callouts using hardcoded URLs or credentials in Apex code.
- Flag: callouts to endpoints not in the org's remote site settings
  (
CSP / remote site settings).

### 9. MuleSoft vs point-to-point assessment
- If MuleSoft  is present: verify
  that it is used for all integration routing; flag bypasses.
- If point-to-point: flag integrations > configurable complexity threshold
  that should be routed through a middleware layer.
- Flag: fan-out from Salesforce to > configurable number of external systems
  without a message broker.
