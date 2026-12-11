# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- Complete admin role assignments: account admins, workspace admins, metastore admins, and their provisioning path.
- Identity integration configuration: SCIM enabled/disabled, OAuth/federation provider, group nesting support.
- Service principal inventory: workload, secret rotation cadence, usage pattern (CI/CD, batch, API).
- Token policy: PAT vs OAuth ratio, max lifetime enforcement, token scope coverage.
- IP access list configuration: allow list, block list, total CIDR count.
- Serverless network policy: FQDN allowlist, storage allowlist, destination count.
- Secret scope inventory: scope names, permission assignments, logging patterns that might leak redacted values.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Load Context7 when the user needs to confirm current Databricks SDK, CLI, or Terraform provider support for SCIM, OAuth, or identity federation — upstream docs may have changed.
- Do NOT use Context7 for Databricks service behaviour (admin role semantics, token revocation, IP access list evaluation); those are static and do not version.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
