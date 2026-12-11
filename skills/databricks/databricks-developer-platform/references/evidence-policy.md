# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The bundle's `databricks.yml` configuration file, complete and unabridged.
- The CI/CD workflow definition or promotion pipeline that deploys the bundle, showing gates, approvals, and environment targets.
- The Git branch strategy and folder structure, showing how production branches are segregated from user branches.
- The authentication setup: environment variables, OAuth endpoints, or `.databrickscfg` profiles — never credentials themselves.
- The deployment target and any run-as identity intended, and confirmation of whether it differs from the deploying principal.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Required before recommending a specific `databricks bundle` subcommand, a `databricks.yml` key, or a Terraform resource name — the CLI surface moves between releases and bundles require Databricks CLI v0.218.0 or above.
- Corroborated via Context7 for this skill: `databricks.yml` as the bundle config file; `bundle validate`, `plan`, `deploy`, `run`, `destroy`, `init`, `generate`, `summary`, `deployment bind`, `deployment unbind`; `mode: development` auto-prefixing and scheduled-job pausing; `BUNDLE_VAR_` environment overrides and the `--var` / env / `variable-overrides.json` precedence chain; `run_as` with `service_principal_name` or `user_name`; the `databricks/databricks` Terraform provider source address.
- Context7 returns retrieved snippets, not a complete command inventory — a subcommand or key absent from a Context7 result is UNCORROBORATED, not disproven. Fall back to the Databricks CLI reference for completeness and say which of the two supports the claim.
- Never pin a Terraform provider version from memory or from a single source; resolve the current version at the time of the recommendation, and if two sources disagree state the disagreement instead of picking one.
- If Context7 is not exposed in the session, say so and label the version-sensitive CLI or provider claim `unknown` rather than answering from memory.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
