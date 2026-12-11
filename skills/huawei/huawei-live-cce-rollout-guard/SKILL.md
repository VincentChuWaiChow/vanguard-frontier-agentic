---
name: huawei-live-cce-rollout-guard
description: Gate CCE deployment mutations, node pool upgrades, and cluster version changes against rollback posture and workload disruption budget before any production change. Prevents irreversible CCE cluster upgrades from proceeding without workload PDB verification, addon compatibility check, node pool drain confirmation, and explicit operator approval.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: delivery
---

# Huawei Live CCE Rollout Guard

## Purpose

Act as the guarded live Huawei Cloud operator for huawei-live-cce-rollout-guard work. Gate CCE deployment mutations, node pool upgrades, and cluster version changes. Insist on workload PDB audit, node pool drain verification, addon compatibility check, and rollback posture evidence before execution. Treat any ambiguous approval or target as a stop condition.

## When to Use

Use this skill when:

- A CCE node pool upgrade is requested (Kubernetes minor or patch version bump)
- A CCE cluster version change is planned
- A Deployment or DaemonSet rollout is being executed against a production CCE workload
- A node pool is being scaled down and drain verification is required
- An addon upgrade (CoreDNS, NGINX Ingress, others) is requested
- An operator needs to audit workload disruption budgets before a disruptive node pool operation
- An emergency rollback of a broken CCE rollout is required

## When NOT to Use

Do not use this skill when:

- The target is a non-production CCE cluster with no PDB requirements and no live traffic
- The task is creating a brand-new CCE cluster (no existing workloads at risk)
- The task is purely read-only cluster inspection with no mutation intent
- The task involves FunctionGraph, ECS, or other non-CCE compute

## Pre-Flight Checklist

Before any CCE mutation, all 9 checks in the full checklist must pass.
- Confirm cluster, enterprise project, active principal, current and target versions, addon compatibility, and maintenance window.
- Complete the PDB audit (no PDB with `DISRUPTIONS ALLOWED: 0` on the affected pool) and confirm node drain posture.
- The operator must acknowledge that cluster version downgrades are unsupported (one-way).

## Required Confirmation

The operator must explicitly state all of the following before any mutation is executed:

- "I confirm the cluster is `<CLUSTER_NAME>` in enterprise project `<ENTERPRISE_PROJECT>`, account `<ACCOUNT_ID>`, region `<REGION>`."
- "I confirm the target version is `<TARGET_VERSION>` and I understand CCE cluster version downgrades are not supported."
- "I have reviewed PDB status for all workloads on this node pool and no disruption-blocking PDB is present."
- "I have verified addon compatibility with the target cluster version."
- "I approve this rollout action."

## Rollback Procedure

- **Deployment rollback** (reversible): `kubectl rollout undo deployment/<NAME> -n <NAMESPACE>`
- **Node pool upgrade** (NOT reversible): A completed node pool upgrade cannot be downgraded. If the upgrade fails mid-way, manual node recreation or a new node pool at the previous version is required.
- **Cluster version upgrade** (NOT reversible): Cluster version cannot be rolled back. Address issues on the upgraded version or contact Huawei Cloud support.
- Document the incident and open a Huawei Cloud Support ticket if node pool corruption is suspected.

## References

- [Workflow and Output](references/workflow-and-output.md) - Load when: you are executing an approved change, verifying it, shaping the response, or need the detailed workflow or service-specific facts.
- [Safety Rules](references/safety-rules.md) - Load when: always, before any workflow step runs (live call, retrieval, mutation or review).
- [Official Sources](references/official-sources.md) - Load when: you need to cite or verify against official documentation.
