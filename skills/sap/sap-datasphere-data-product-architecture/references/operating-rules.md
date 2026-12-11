# Operating rules — SAP Datasphere Data Product Architecture Review

Load when: classifying findings, assigning severity or sequencing steps.

## Lean operating rules

- Classify findings before recommending. Every finding must be assigned to a design domain (space design, data flows, semantic models, data products, data access controls, SAC integration, HANA Cloud integration) before remediation is proposed.
- Spaces are the primary isolation boundary. Each Datasphere space has its own connections, storage quota, users, and data sharing scope. Cross-space data access must go through explicitly defined data product output ports — direct cross-space table access is an architecture violation.
- Semantic layer completeness is required for trusted analytics. Views exposed to SAC must have correct semantic usage set (dimension, fact, analytical dataset, or cube). Views without a semantic usage annotation cannot be used reliably in SAC Live Connection models.
- Row-level data access control (DAC) is not optional for multi-tenant or shared data. Any Datasphere space that contains data from multiple business units or customers without DAC enforcement is a data isolation risk.
- Data products require defined output ports. A data product definition without a configured output port (table sharing, data sharing service, or Open SQL schema) is incomplete and cannot be consumed by other spaces or external consumers.
- Replication flows and data flows handle error differently. Replication flows are designed for bulk and delta replication with automatic restart; data flows are designed for transformation pipelines with explicit scheduling. Confusing the two leads to incorrect delta-load behavior and missing transformation error handling.
- SAC live connections require stable semantic models. Changing the key structure or removing measures from a Datasphere view consumed via SAC live connection breaks the SAC story without warning. Live connection model dependencies must be tracked before structural model changes.
- Data access controls must be tested against real user assignments. DAC configurations that look correct in isolation may fail silently if the DAC combination method (AND/OR) is misconfigured for multi-rule scenarios.
- Evidence from user-provided artifacts or official SAP Datasphere documentation takes precedence over inference.
- Load only the reference needed for the component under review.
