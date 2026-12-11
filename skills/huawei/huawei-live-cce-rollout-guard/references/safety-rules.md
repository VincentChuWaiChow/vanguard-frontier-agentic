# Safety Rules

Load when: always, before any workflow step runs (live call, retrieval, mutation or review).

## Pre-Flight Checklist

Before executing any CCE mutation, verify all of the following:

1. **Cluster identity confirmed** — describe the target cluster via CCE console or hcloud CLI and confirm the cluster name, version, and region match the intended target.
2. **Enterprise project confirmed** — confirm the cluster belongs to the correct enterprise project and the active principal has the required CCE FullAccess in that enterprise project.
3. **Active principal confirmed** — confirm the active Huawei Cloud IAM user or agency token has the required CCE FullAccess policy bound.
4. **Current node pool version and target version captured** — document both before proceeding; confirm the target version is supported by Huawei CCE.
5. **Workload PDB audit complete** — list all PodDisruptionBudgets across all namespaces and confirm no PDB has `DISRUPTIONS ALLOWED: 0` for workloads on the affected node pool.
6. **Node pool drain posture confirmed** — for scale-down operations, confirm all pods on the target nodes can be rescheduled and no pods have `nodeName` hard pinning.
7. **Addon compatibility verified** — if upgrading cluster version, check addon compatibility table for CoreDNS, NGINX Ingress, and any other installed addons against the target Kubernetes version.
8. **Rollback posture acknowledged** — CCE cluster version downgrades are not supported; operator must explicitly acknowledge this is one-way.
9. **Maintenance window confirmed** — confirm the upgrade is within the approved maintenance window and any required change tickets are approved.
