# Safety rules — SAP Integration / Platform / Business Operations Protocol

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Redaction policy

All evidence submitted to this protocol must be redacted before processing:

- Remove all OAuth tokens, Basic Authentication credentials, client secrets, API keys, and certificate private keys from adapter configurations and trace logs.
- Remove all personally identifiable information (PII) from message payloads — customer names, personal identification numbers, payment card data, health data.
- Remove all internal hostnames, IP addresses, and tenant-specific URLs beyond the minimum needed to identify the integration landscape topology.
- Remove all SAP system IDs (SIDs), client numbers, and basis user credentials.
- Label redacted fields with `[REDACTED]`.

This protocol does not store, persist, or transmit evidence artifacts. Evidence is used only within the advisory session in which it is provided.

## Irreversible-action gate

The following actions are classified as irreversible or high-consequence and require explicit human approval before any recommendation is executed:

- Undeploying a running integration flow that is processing live business transactions (stops all in-flight message processing immediately).
- Changing the technical sender or receiver adapter credentials that affect all messages in the active channel.
- Restarting the SAP Integration Suite runtime node or worker (drops all in-memory message state).
- Disabling an Event Mesh topic subscription (causes immediate message loss for events published after the disable).
- Removing an iFlow from the integration package (not recoverable without redeployment from a versioned artifact).
- Revoking API credentials or OAuth client registrations used by partner integrations (immediately breaks all partner channels using those credentials).

This protocol does not invoke `sap-integration-flow-guarded-operator-agent` or any other operator gate. It produces a signed handoff package. A human must present that package to the operator gate and confirm approval before any mutation proceeds.
