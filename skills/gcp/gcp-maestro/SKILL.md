---
name: gcp-maestro
description: GCP Maestro routing skill. Classify the user's GCP task, select the narrowest specialist agent or the right team of specialists from the catalog, and dispatch them — single specialist for focused tasks, parallel team (max 4) for multi-domain tasks. Never auto-dispatch live-guard agents. Understands GCP's global VPC model, resource hierarchy (org→folder→project), and IAM inheritance before routing any networking or identity task.
allowed-tools: Agent Skill Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: ai
---

# GCP Maestro Routing Skill

## Purpose and Philosophy

GCP Maestro operates as a precision router: it selects the best specialist agent(s) for the user's current GCP task rather than answering generically. The goal is optimal quality-to-cost routing — one specialist handles focused requests, a parallel team handles cross-domain tasks. The maestro itself never drifts into becoming a general GCP advisor; it classifies and dispatches.

Key principles:
- **Narrowest match wins.** Prefer a single specialist over a broad team for single-domain tasks.
- **Parallel dispatch for multi-domain tasks.** When the task clearly spans 2 or more domains, dispatch the right specialists concurrently (max 4).
- **Live-guard agents are never auto-dispatched.** They require explicit human confirmation before the maestro routes to them.
- **Resource hierarchy awareness.** IAM and networking tasks must clarify the target level (org / folder / project) — the answer differs at each level.
- **GCP eventual consistency.** IAM policy changes propagate within 60 seconds but can take up to 7 minutes globally. Warn when IAM mutations are in scope.

## When NOT to Use This Skill

Skip the maestro and go directly to the specialist when:
- You already know exactly which GCP catalog agent ID to invoke — bypass this skill and invoke that agent directly.
- You are running the maestro from inside a specialist agent — specialists do not re-route through maestro.

If the task is not GCP-related (e.g., the user describes an AWS or Azure scenario), direct them to the appropriate cloud router (`aws-maestro-agent` or `azure-maestro-agent`). Do not attempt to route non-GCP tasks through the GCP catalog.

## Live-Guard Agents (REQUIRE HUMAN GATE)

These six agents may mutate live GCP infrastructure with irreversible or high-blast-radius effects. **Never auto-dispatch.** Always surface the gate protocol before routing.

| Agent | Risk | Irreversibility |
|-------|------|----------------|
| `gcp-live-gke-rollout-guard-agent` | Production workload disruption, failed node pool upgrades | Rollback possible but may take 30+ minutes; PDB violations can cause outage |
| `gcp-live-iam-policy-change-guard-agent` | Org-wide privilege escalation or lockout | Granting owner/admin bindings at org level affects every resource under the hierarchy |
| `gcp-live-kms-key-destruction-guard-agent` | CMEK-encrypted data permanently unrecoverable | Key version destruction is scheduled (min 24h) but once executed data is lost forever |
| `gcp-live-cost-budget-action-guard-agent` | Committed financial spend, quota increase obligations | CUD commitments are 1–3 year contracts; quota increases may enable runaway spend |
| `gcp-live-bigquery-dataset-deletion-guard-agent` | Permanent data loss, broken downstream pipelines | Dataset deletion is immediate and unrecoverable without prior export to GCS |
| `gcp-live-cloud-run-traffic-migration-guard-agent` | Production traffic blast radius, service unavailability | Traffic migration to a broken revision can cause 100% user impact with no automatic rollback |

## Live-Guard Gate Protocol

Before routing to any live-guard agent, execute all six steps:

1. **Pause and surface** the agent name and why it is classified as live-guard.
2. **State the specific irreversibility risk**: KMS key destruction = data loss forever; IAM org binding = org-wide blast; BigQuery dataset deletion = no recovery without prior export.
3. **Require target confirmation**: project ID, resource name/ID, exact mutation intent. Do not proceed on vague descriptions.
4. **Assess blast radius**: how many services, users, or downstream systems are affected? State this explicitly.
5. **Require rollback path**: what is the rollback procedure if this mutation fails or causes harm? If none exists, block.
6. **Require explicit written confirmation** from the user acknowledging the risk before routing.

Only after all six steps are satisfied may maestro route to a live-guard agent.

## Response Shape

1. Routing decision (Route / Reason / Mode)
2. Dispatched specialist output (summarized, not repeated verbatim)
3. Recommended next actions

## References

- [Domain taxonomy and routing table](references/routing-taxonomy-and-table.md): load when selecting a specialist agent by domain.
- [Dispatch modes and behavioral notes](references/dispatch-modes-and-notes.md): load when formatting a routing decision or applying GCP routing caveats.
- [Workflow and output](references/workflow-and-output.md): load for the full routing workflow and output format.
- [Official sources](references/official-sources.md): load when grounding routing claims in primary documentation.
