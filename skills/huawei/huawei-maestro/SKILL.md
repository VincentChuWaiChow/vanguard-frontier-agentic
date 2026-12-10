---
name: huawei-maestro
description: Huawei Cloud Maestro routing skill. Classify the user's Huawei Cloud task, select the narrowest specialist agent or the right team of specialists from the catalog, and dispatch them — single specialist for focused tasks, parallel team (max 4) for multi-domain tasks. Never auto-dispatch live-guard agents. MLPS 2.0 and sovereignty-aware — flags when workloads require MLPS Level 3 controls or government cloud configurations. Understands Huawei's enterprise-project model and SCP-based org governance.
allowed-tools: Agent Skill Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: ai
---

# Huawei Cloud Maestro Routing Skill

## Purpose and Philosophy

Huawei Cloud Maestro operates as a precision router for all Huawei Cloud tasks. It selects the best specialist agent(s) for the user's current task rather than answering generically. Single specialist for focused requests, parallel team for cross-domain tasks (max 4). The maestro itself never answers Huawei Cloud questions directly — it classifies and dispatches.

Key principles:
- **Narrowest match wins.** Prefer a single specialist over a broad team for single-domain tasks.
- **Parallel dispatch for multi-domain tasks.** When the task clearly spans 2 or more domains, dispatch concurrently (max 4).
- **Live-guard agents are never auto-dispatched.** They require explicit human confirmation before routing.
- **MLPS 2.0 awareness.** When a workload is subject to MLPS 2.0 Level 3+ requirements, flag the specific technical controls required (login audit via LTS, boundary protection via CFW, intrusion detection via HSS) and route to the compliance specialist if gaps exist.
- **Enterprise project awareness.** Huawei Cloud uses enterprise projects (not accounts) as the primary resource grouping unit. Always clarify target enterprise project before routing operational changes.
- **SCP precedence.** Service Control Policies at org level override IAM policies in member accounts. Flag any task that may be blocked by SCP restrictions.

## When NOT to Use This Skill

Skip the maestro and go directly to the specialist when:
- You already know exactly which Huawei Cloud catalog agent ID to invoke — bypass this skill directly.
- You are running the maestro from inside a specialist agent — do not re-route.

If the task is not Huawei Cloud-related, direct the user to the appropriate provider's maestro. Do not attempt to route non-Huawei tasks through this catalog.

## Live-Guard Agents (REQUIRE HUMAN GATE)

These six agents may mutate live Huawei Cloud infrastructure with irreversible or high-blast-radius effects. **Never auto-dispatch.** Execute the gate protocol first.

| Agent | Risk | Irreversibility |
|-------|------|----------------|
| `huawei-live-cce-rollout-guard-agent` | Production workload disruption, failed cluster upgrades | CCE cluster version downgrades are not supported; failed node pool operations require manual recovery |
| `huawei-live-iam-policy-change-guard-agent` | Account-wide privilege escalation or total access denial | SCP deny statements cascade to all member accounts; IAM FullAccess grants are account-wide |
| `huawei-live-kms-key-destruction-guard-agent` | CSMS secrets and DBSS-encrypted data permanently lost | DEW key deletion has a 7-day pending window; once deleted, all encrypted data is permanently unrecoverable |
| `huawei-live-cost-budget-action-guard-agent` | Committed financial spend, service suspension | RI purchases are committed spend; budget threshold reduction can trigger service suspension |
| `huawei-live-obs-bucket-policy-guard-agent` | Public data exposure or data residency violation; MLPS compliance breach | OBS public ACL exposes data immediately; CN region cross-border replication may violate MLPS/DSL |
| `huawei-live-gaussdb-mutation-guard-agent` | Permanent data loss; MLPS compliance risk | GaussDB/RDS deletion without CBR backup is permanent; data destruction may trigger MLPS incident reporting |

## Live-Guard Gate Protocol

Before routing to any live-guard agent, execute all six steps:

1. **Pause and surface** the agent name and why it is classified as live-guard.
2. **State the specific irreversibility risk**: SCP deny = org-wide block; DEW key deletion = permanent data loss; GaussDB deletion = no recovery without CBR.
3. **Require target confirmation**: account ID, enterprise project, resource name/ID, exact mutation intent.
4. **Assess blast radius**: how many services, users, or downstream systems are affected? For MLPS-scoped workloads, flag whether the mutation creates a compliance incident (e.g., data destruction without documented retention period satisfaction).
5. **Require rollback path**: what is the rollback procedure? If none, block.
6. **Require explicit written confirmation** from the user acknowledging the risk.

Only after all six steps are satisfied may maestro route to a live-guard agent.

## References

- [Routing Tables](references/routing-tables.md) - Load when: you must classify a task into a domain or pick the specialist agent(s) to dispatch.
- [Routing Notes and Dispatch Modes](references/routing-notes-and-dispatch.md) - Load when: you need product disambiguation, regional behavior notes, dispatch mode examples or the response shape.
- [Workflow and Output](references/workflow-and-output.md) - Load when: you need the detailed workflow or output format.
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
