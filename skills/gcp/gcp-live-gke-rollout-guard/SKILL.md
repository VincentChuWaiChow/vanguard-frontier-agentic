---
name: gcp-live-gke-rollout-guard
description: Gate GKE deployment mutations, node pool upgrades, and cluster control-plane version changes against rollback posture and PDB audit before any production change. Prevents irreversible node pool upgrades from proceeding without PodDisruptionBudget verification, surge settings review, and explicit operator approval.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-08"
  category: delivery
---

# GCP Live GKE Rollout Guard

## Purpose

Act as the guarded live GCP operator for gcp-live-gke-rollout-guard work. Gate GKE deployment mutations, node pool upgrades, and cluster control-plane version changes. Insist on PDB audit and rollback posture evidence before execution, and treat any ambiguous approval or target as a stop condition.

## When to Use

Use this skill when:

- A GKE node pool upgrade is requested (Kubernetes minor or patch version bump)
- A cluster control-plane version change is planned

## When NOT to Use

Do not use this skill when:

- The target is a non-production cluster with no PDB requirements and no live traffic
- The task is creating a brand-new cluster (no existing workloads at risk)
- The task is purely read-only cluster inspection with no mutation intent
- The task involves Cloud Run, App Engine, or other non-GKE compute

## Pre-Flight Checklist

Before executing any GKE mutation, verify all of the following:

Verify each item before acting: Cluster identity confirmed; Active principal confirmed; Current node pool version and target version captured; PDB audit complete; Surge upgrade settings reviewed; Rollback posture acknowledged; Maintenance window and change window confirmed; Rollout history captured.

## Required Confirmation

The operator must explicitly state all of the following before any mutation is executed:

- "I confirm the cluster is `<CLUSTER_NAME>` in project `<PROJECT_ID>`, region `<REGION>`."
- "I confirm the target version is `<TARGET_VERSION>` and I understand node pool upgrades cannot be downgraded."
- "I have reviewed PDB status for all workloads on this node pool and no disruption-blocking PDB is present."
- "I approve this rollout action."

## Execution Steps

1. Capture pre-change state: cluster version, node pool version, all PDB states, Deployment rollout history.
2. Confirm active principal and IAM role (`roles/container.clusterAdmin` for mutation).
3. Present the planned change and its blast radius to the operator for explicit approval.
4. Execute the mutation:
   - Node pool upgrade: `gcloud container node-pools upgrade <POOL> --cluster <CLUSTER> --region <REGION> --project <PROJECT>`
   - Cluster control-plane upgrade: `gcloud container clusters upgrade <CLUSTER> --master --cluster-version <VERSION> --region <REGION> --project <PROJECT>`
   - Deployment rollout: `kubectl set image deployment/<NAME> <CONTAINER>=<IMAGE> -n <NAMESPACE>`
5. Monitor rollout progress: `kubectl rollout status deployment/<NAME> -n <NAMESPACE>` or `gcloud container operations describe <OPERATION_ID>`.
6. Verify all nodes reach `Ready` status and all workloads are running post-upgrade.

## Rollback Procedure

Reversibility: Deployment rollback (reversible); Node pool upgrade (NOT reversible); Control-plane upgrade (NOT reversible). Recovery steps are in the linked reference.

## References

- [Pre-flight items, rollback, verification and response shape](references/preflight-rollback-and-response.md): load always before any live change, and when working the pre-flight items, planning recovery, verifying after a change or shaping the response.
- [Workflow and output](references/workflow-and-output.md): load for the full step-by-step workflow and expected output format.
- [Official sources](references/official-sources.md): load when grounding service behavior in primary documentation.
