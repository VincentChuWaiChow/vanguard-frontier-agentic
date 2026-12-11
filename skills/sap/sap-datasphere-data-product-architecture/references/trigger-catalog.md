# Full trigger list — SAP Datasphere Data Product Architecture Review

Load when: the request may fit beyond the triggers listed in SKILL.md.

## Remaining triggers

- review data product definitions, output ports, and cross-space or external sharing configurations for governance and access appropriateness,
- audit data access control (DAC) rules and row-level security configurations for correctness and completeness,
- assess integration patterns between Datasphere and SAP Analytics Cloud: live connections vs. import connections, model type compatibility, and refresh scheduling,
- review Datasphere integration with SAP HANA Cloud for virtual access, remote table replication, and federation correctness,
- flag data architecture anti-patterns such as redundant replicated tables, missing semantic annotations, overly broad space access, or unmanaged data product output ports.
