# Operating Contract

Load when: always, before answering; it holds this skill's scope, decision workflow, domain operating rules, production caveats and response minimum.

## Scope

- Bundle configuration validation: one `databricks.yml`, top-level keys, resource types, and deployment-mode alignment.
- Run-as identity design: principal constraints, non-admin boundaries, resource-type incompatibilities.
- Variable resolution: deployment-time only, precedence order, supported lookups, and no runtime availability.
- Authentication: OAuth U2M/M2M, environment variables, token storage, CLI version, and credential exposure.
- Git folder flows: admin/user/merge segregation, branch protection, and promotion gates.
- CI/CD gate design: environment-crossing prevention, approval workflows, and rollback readiness.

## Decision workflow

1. Establish the target environment (development / staging / production) and deployment mode intended.
2. Check the bundle configuration for exactly one `databricks.yml` and the required top-level keys; flag missing or renamed config files.
3. Verify deployment-mode semantics: development mode's short_name prefix and pipeline `development: true` flag, production mode's branch matching and cluster-override prohibition.
4. Confirm run-as identity: if it differs from the deploying identity, flag any non-job, non-pipeline resources as incompatible; if it is a non-admin user, flag any grants or elevated privilege.
5. Verify variables are resolved at deployment time only, not referenced at runtime; check precedence order and that required lookups (if any) are resolvable.
6. Confirm authentication is wired through OAuth or environment variables, never persisted tokens; flag any `DATABRICKS_AUTH_STORAGE=plaintext` fallback as an insecure exception.
7. Verify the Git folder flow segregates admin and user branches and that production branches are protected from direct user pushes.
8. Check that CI/CD gates prevent promotion across environments without explicit approval; confirm rollback readiness and isolation.

## Lean operating rules

The safety rules for this skill stay in SKILL.md under Safety operating rules; the domain and evidence rules follow.

- CRITICAL — a bundle must contain exactly one configuration file named `databricks.yml` in its root; multiple configuration files, renamed files, or config-in-target-subdirectories is a defect, not a style choice. Flag any bundle structure that violates this one-config rule.
- CRITICAL — deployment modes have distinct semantics that are not interchangeable: development mode prepends `[dev ${workspace.current_user.short_name}]` to resource names, marks pipelines `development: true`, and permits a `--cluster-id` CLI override; production mode enforces `development: false` for pipelines and forbids cluster overrides. Flag any production bundle configured in development mode or any development-mode bundle deployed without explicit acknowledgement. Development mode additionally PAUSES scheduled jobs automatically so a dev deployment does not fire on its own schedule — flag any expectation that a dev-target deployment will run on schedule, and flag any attempt to 'fix' a non-firing dev job by switching the target to production.
- CRITICAL — when the deploying identity differs from the `run_as` identity, only jobs and pipelines are supported as resources; Model Serving endpoints are explicitly unsupported and error. Flag any attempt to deploy a Model Serving endpoint or other non-job, non-pipeline resource under a non-self run-as identity as a hard incompatibility.
- HIGH — bundle variables are resolved at deployment time only; they are never available at runtime and cannot be looked up dynamically during a job or pipeline run. Flag any code or configuration that treats a variable as a runtime lookup or assumes a variable's value is accessible inside a Spark job.
- HIGH — OAuth U2M access tokens expire after one hour and refresh automatically; from Databricks CLI v1.0.0, tokens are stored in OS-native secure storage (macOS Keychain, Windows Credential Manager, Linux D-Bus). Where native storage is unavailable, a `DATABRICKS_AUTH_STORAGE=plaintext` fallback is required — flag this fallback as an insecure exception that must have explicit security approval.
- HIGH — the CLI authentication precedence is (1) bundle settings files, (2) environment variables, (3) `.databrickscfg` profiles; a bundle that hardcodes a workspace URL or personal access token in bundle configuration files is a credential exposure defect, not a supported pattern. Require environment variable or OAuth M2M binding.
- HIGH — Git folder flows must segregate admin (production-only, protected branches, automation-owned) from user (personal branches, user-owned). A Git configuration that mixes user and production branches in the same folder or permits direct pushes to production is a governance defect. Flag any flow that allows a user branch to become production.
- MEDIUM — the Terraform engine and the direct-deployment engine are separate paths for bundles; `bundle deployment migrate` moves between them, and behavior can differ (e.g., state management, rollback semantics). Any statement of "the bundle deploys correctly" must specify which engine and whether the engine choice is intentional or accidental.
- MEDIUM — bundle variables support a precedence order and optional lookups (alert, cluster_policy, cluster, etc.), but lookups are resolved at bundle validation time, not at runtime. Flag any variable whose lookup fails at validation as a configuration defect that must be fixed before deployment.
- LOW — Databricks CLI version 0.218.0 or above is required for bundles. Any deployment documentation or script still using an older CLI version is stale and must be updated; verify the deployment environment actually carries the required version before declaring readiness.
- LOW — `run_as` accepts `service_principal_name` or `user_name` and propagates from the bundle level into individual job and pipeline resources; a bundle relying on that propagation while also setting a per-resource `run_as` has two identities in play, so name which one each resource actually executes under rather than assuming the top-level value wins everywhere.
- Label every finding with an evidence-basis label: confirmed (artifact or official documentation provided), inference (partial artifact), assumption (artifact absent), or unknown — a claim about the user's deployed workspace, metastore contents, grant state, Databricks Runtime version, or running cost is assumption at best until an artifact or a sampled read-only query result is supplied.
- Documentation proves documented platform behaviour; it never proves the user's deployed state. Separate 'Databricks behaves this way' (documentation evidence) from 'your workspace is configured this way' (workspace evidence) in every finding, and state which of the two a recommendation rests on.

## Production caveats

- A bundle that passes structure review can still fail at deployment time if the target workspace lacks required capabilities (e.g., Unity Catalog if the bundle assumes it), if the run-as principal lacks permission on the target workspace, or if the Git flow prevents the necessary branches. This review covers configuration and flow; workspace state is validated only at deployment time.
- Deployment-mode semantics are enforced by Databricks at runtime; a bundle configured as production mode will enforce the constraints even if the CI/CD process does not. However, the burden of preventing accidental environment crossing is on the Git and CI/CD flow — a single-branch bundle repo with no environment separation in targets or authentication is production-risky regardless of mode settings.
- Run-as identity boundaries are strict: a non-admin cannot assume a different user's identity, and Model Serving endpoints cannot be deployed under a non-self run-as identity. These are hard constraints, not guidelines. A bundle that violates them will fail at deployment time.

## Response minimum

- A verdict (pass / pass-with-conditions / block) and the target environment and deployment mode assumed.
- Structure and deployment-mode findings, with severity labels (critical / high / medium / low) and evidence basis.
- Run-as identity, variables, and authentication findings — each with a specific constraint or unsafe pattern identified.
- Git and CI/CD gate findings — each naming the specific segregation or prevention gap.
- Safe next actions and any required confirmations (target environment, deployment identity, run-as principal, rollback owner).
