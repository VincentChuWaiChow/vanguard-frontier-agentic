# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- Complete sensitive-data inventory: table names, column names, data classification (PII/PCI/healthcare/financial).
- Row filter and column mask definitions: scope (catalog/schema/table), UDF code, deterministic flag, cost expectations.
- ABAC policy inventory: scope (catalog/schema/table), policy definitions, object-creation auto-evaluation.
- Data classification status: AI-driven scanning enabled, backfill enabled/disabled (and justification), framework coverage.
- Deletion and GDPR mechanics: DELETE/MERGE procedures, REORG PURGE if deletion vectors enabled, VACUUM retention window.
- Delta Sharing recipient list and egress-cost assumptions; OpenSharing CIDR cap check.
- Encryption and residency: tier confirmation (Enterprise?), Geo zone, cross-Geo processing opt-in status.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Load Context7 when the user needs to confirm current Databricks SDK, Terraform provider, or API support for ABAC, classification frameworks, or Delta Sharing recipient controls — upstream docs may have changed.
- Do NOT use Context7 for Databricks service behaviour (mask cost, VACUUM retention, deletion-vector REORG requirement, Geo residency); those are static and do not version.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
