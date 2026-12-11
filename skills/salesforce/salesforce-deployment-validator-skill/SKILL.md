---
name: salesforce-deployment-validator-skill
description: "Runs `sf project deploy validate` against a SANDBOX or non-production org to surface deployment issues, test failures, and metadata dependency problems WITHOUT committing changes. T2 sandbox-mutating but reversible (dry-run only — no commit occurs). Production org targets are REFUSED — production deploys require human approval via salesforce-live-guard-agent. Feeds salesforce-change-impact-analyst-agent. TRIGGER when: user wants to validate a deployment package, dry-run a manifest, check pre-deploy test coverage, verify metadata dependencies, preview change impact in a sandbox. Trigger phrases: \"validate this deploy\", \"dry-run the deployment\", \"check deployment manifest\", \"validate package.xml\", \"test deploy to sandbox\", \"deployment preflight\". DO NOT TRIGGER when: user wants to commit to production (T3 PROHIBITED — route to salesforce-live-guard-agent for HITL); when only static review is needed (use salesforce-metadata-review-skill); when bulk data ops are needed (use salesforce-bulk-data-ops-skill)."
license: MIT
allowed-tools: Bash(sf project deploy validate:*) Bash(sf org display:*) Bash(sf apex run test:*) Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: 0.1.0
  updated: 2026-05-21
  category: operational
  lifecycle: experimental
  execution_tier: sandbox-mutating
  mcp_servers: []
  oauth_scopes: ["api", "refresh_token"]
  run_as_permissions:
    required: ["Deploy (Metadata API)", "View All Data (sandbox-only)"]
    denied: ["ModifyAllData (production)", "Customize Application (production)", "Manage Connected Apps"]
---

# salesforce-deployment-validator-skill

Sandbox-only deployment dry-run under T2 scope. This skill validates a
deployment package without committing any changes. It is a **preflight check**,
not a deployment. Production org targets are a hard refusal — any commit to
production must be routed through `salesforce-live-guard-agent` with explicit
human approval.

## When This Skill Owns the Task
Use `salesforce-deployment-validator-skill` when the work requires **pre-deploy
validation** in a non-production environment:
- "Validate this package.xml against our UAT sandbox before we ship"
- "Dry-run the deployment — I need to see test results before promoting"

**This skill NEVER commits changes.** The `--check-only` flag is always
active. The `--dry-run` semantic is enforced structurally — no commit path
exists in this skill.

The full example list and the delegation table (production, static review, bulk data, SCA, change impact) are in the Trigger Catalog.

## Required Context
- Confirm package path, target sandbox alias, test classes and scope first; do not guess the target org alias.

## Workflow
- Verify the target is not production, refuse if it is, check Run As permissions, validate, capture results, emit the audit envelope, hand off, and apply stop conditions.

## Safety
- Production org target: hard refusal, emit a refusal envelope, route to `salesforce-live-guard-agent`; verify sandbox via `sf org display` before any API call.
- Never run `sf project deploy start` or any commit; never accept a raw instance URL or session token; never echo credentials.
- Apex changes without a test specification: stop and require the test class list.
- Connected App allowlist mismatch: stop and escalate; prod-sourced sandbox refresh is production-equivalent for data privacy.
- Timeout with no result is Inconclusive (no automatic re-run); manifest hash mismatch: stop and re-confirm.
- Audit envelope is emitted on every execution, including refusals.
- Full refusal triggers, stop conditions and security notes: [Safety Rules](references/safety-rules.md) — Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Reference File Index

| File | When to read |
|---|---|
| `references/cli-commands.md` | sf CLI deploy validate command flags, sf apex run test, sf org display, manifest formats |
| `references/production-refusal-rules.md` | Detection rules for production orgs, refusal audit emission, live-guard routing |
| `references/test-selection-strategy.md` | RunSpecifiedTests vs. RunLocalTests vs. RunAllTestsInOrg; 75% coverage; test list construction |

- [Trigger Catalog](references/trigger-catalog.md) — Load when: deciding whether this skill owns the task or which skill to delegate to.
- [Required Context](references/required-context.md) — Load when: gathering inputs before running any validation.
- [Workflow](references/workflow.md) — Load when: running the validation steps.
- [Quality Rubric](references/quality-rubric.md) — Load when: scoring validation quality before emitting results.
- [Response Contract](references/response-contract.md) — Load when: emitting the audit envelope, composing output, or handing off.
