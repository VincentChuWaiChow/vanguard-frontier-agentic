# Required evidence — SAP Integration / Platform / Business Operations Protocol

Load when: checking that the activating party has supplied enough evidence.

## Required evidence

Before this protocol can produce a handoff package, the activating party must supply:

1. **Incident or error description** — a written description of the failure, including error messages, error codes, impacted integration flows or APIs, and the business process affected.
2. **Integration flow identifier** — the iFlow ID or name, tenant URL (sanitized — no credentials), and the SAP Integration Suite runtime node or cluster on which the failure occurred.
3. **Timeline** — when the failure first occurred, whether it is ongoing, and what changed immediately before the failure (deployment, configuration update, dependency change, or nothing identified).
4. **Monitoring artifacts** — message processing log excerpts, Cloud ALM alert details, or equivalent monitoring data (redacted of PII and credentials).
5. **Business impact statement** — which business process is affected, how many transactions or users are impacted, and whether a business-process outage has been declared.

Optional but recommended:

- SAP Cloud ALM health monitoring dashboard export or screenshot.
- Adapter trace log or message processing log for the failing message.
- Partner integration acknowledgment or error response (redacted of credentials).
- Current entitlement inventory if platform-layer quota exhaustion is suspected.
