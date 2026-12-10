---
name: salesforce-release-readiness-skill
description: 'Use this skill when a Salesforce release must be evaluated for deployment readiness. Covers: sandbox refresh strategy, source tracking state, package version diff, destructiveChanges.xml review, test coverage threshold verification, post-deploy steps, rollback plan, comms plan, and approval matrix. Trigger phrases: "is this release ready to deploy", "review the destructive changes for this release", "check our sandbox strategy", "validate the release checklist", "pre-deploy readiness review". Do not use when you need to approve a live production mutation at execution time (use salesforce-live-change-approval-protocol), when code quality is the focus (use salesforce-apex-lwc-code-review-skill), or when automation logic needs review (use salesforce-flow-automation-review-skill). Works from release artifacts and plans only; never requests live org access or executes deployments.'
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-20"
  category: delivery
  lifecycle: experimental
---

# Salesforce Release Readiness Skill

## Purpose
This skill evaluates a Salesforce release for deployment readiness. It produces
a structured readiness assessment covering sandbox strategy, source tracking,
package diff, destructive changes, test coverage, post-deploy steps, rollback
plan, communications plan, and approval matrix. It does not execute deployments,
access live orgs, or authorize production changes.

## When to use
- A Salesforce release is being prepared and readiness must be assessed.
- A change set or DX package deployment is planned and the checklist must be verified.
- A destructiveChanges.xml must be reviewed before a production deploy.
- A release retrospective revealed a gap in the pre-deploy process.

## When not to use
- Live production mutation approval at execution time — use `salesforce-live-change-approval-protocol`.
- Code quality review — use `salesforce-apex-lwc-code-review-skill`.
- Automation logic review — use `salesforce-flow-automation-review-skill`.
- Metadata quality review — use `salesforce-metadata-review-skill`.


## Workflow

1. Confirm the minimum payload: release description, target environment, method, artifacts, rollback plan.
2. Review sandbox refresh, source tracking, package diff, destructive changes and test coverage.
3. Review post-deploy steps, rollback plan, communications plan and approval matrix.
4. Emit the readiness assessment; hand off per the handoff rules.

## Safety and Security Boundaries

- Read-only advisory assessment; never execute deployments or request live org access.
- Never request secrets, OAuth tokens, session IDs, MFA seeds or customer PII; use role references and placeholder IDs.
- Release artifacts must not contain production data samples.
- Destructive changes are irreversible: stop and require a human-authorized rollback plan.
- Test failures mean overall_readiness = not-ready; do not proceed.
- Missing approval matrix is a high-severity finding; escalate regulated-data deletions to compliance review.

## References

- [Minimum payload and workflow](references/workflow.md) - Load when: running an assessment.
- [Output format and handoff](references/response-contract.md) - Load when: producing the assessment or handing off.
- [Safety rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Release checklist](references/release-checklist.md), [rollback strategy](references/rollback-strategy.md) and [test coverage strategy](references/test-coverage-strategy.md) - Load when: judging a specific finding.

