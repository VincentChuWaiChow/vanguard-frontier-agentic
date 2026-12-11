# Trigger Catalog and Delegation

Load when: deciding whether this skill owns the task or which skill to delegate to.

## When This Skill Owns the Task

Use `salesforce-deployment-validator-skill` when the work requires **pre-deploy
validation** in a non-production environment:

- "Validate this package.xml against our UAT sandbox before we ship"
- "Dry-run the deployment — I need to see test results before promoting"
- "Check whether the metadata dependencies are all satisfied in staging"
- "Preflight the change set — what will break?"
- "Give me the Apex test coverage delta for this deployment"

**This skill NEVER commits changes.** The `--check-only` flag is always
active. The `--dry-run` semantic is enforced structurally — no commit path
exists in this skill.

**Delegate elsewhere when:**

| Situation | Skill to use |
|---|---|
| Target is a production org (any commit) | T3 — `salesforce-live-guard-agent` (HITL required) |
| Only static metadata review needed (no org) | `salesforce-metadata-review-skill` |
| Bulk data operations in sandbox | `salesforce-bulk-data-ops-skill` |
| SCA / code quality review of Apex | `salesforce-apex-lwc-code-review-skill` |
| Change impact risk assessment after validation | `salesforce-change-impact-analyst-agent` |

---
