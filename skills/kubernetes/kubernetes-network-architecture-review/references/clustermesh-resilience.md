# ClusterMesh resilience review

Purpose: once ClusterMesh is the chosen multi-cluster mechanism and the CIDR plan is set (see [multi-cluster-and-egress.md](multi-cluster-and-egress.md)), verify its prerequisites, cluster identity, global services and affinity, and test whether cross-cluster failover or disaster-recovery claims hold. Applies to Cilium 1.20.5 documentation. Citations `[K8S-NA-Exx]` resolve in [evidence-ledger.md](evidence-ledger.md).

## The problem this addresses

ClusterMesh makes remote services reachable and shares identity. Teams then claim "if cluster A is lost, cluster B serves the traffic". Successful cross-cluster connectivity is not proven application-level disaster recovery: it shows only that packets and service backends can be exchanged. Data replication, state, capacity and client behavior are separate questions this review does not certify.

## Prerequisites to verify

| Prerequisite | Statement | Source |
| --- | --- | --- |
| Name and ID | Unique human-readable name (max 32 chars, lowercase alphanumeric ends, dashes allowed) and numeric cluster ID 1-255 | [K8S-NA-E01] |
| Cluster count | Default max connected clusters 255; `clustermesh.maxConnectedClusters=511` lowers max cluster-local identities from 65535 to 32767; same value in every cluster; set at install and not changed on existing clusters | [K8S-NA-E02] |
| Addressing | PodCIDRs non-conflicting and unique across clusters and nodes; node InternalIP connectivity between clusters; same datapath mode; Cilium versions at most one minor apart | [K8S-NA-E03] |
| Native routing | Additionally a native routing CIDR covering all PodCIDRs and pod-to-pod IP connectivity across clusters on all ports | [K8S-NA-E03] |
| ID change | Changing cluster ID or name with running workloads requires restarting all workloads because the ID feeds the security identity | [K8S-NA-E04] |

Two items are not stated on the pages reviewed and must not be asserted: the cluster ID range when `maxConnectedClusters=511` [K8S-NA-E05], and which IPAM modes ClusterMesh supports [K8S-NA-E06]. A design relying on IDs above 255 or a specific IPAM mode needs owner evidence.

## Mechanism

- Each cluster runs `clustermesh-apiserver` with etcd, apiserver and kvstoremesh containers. etcd holds local state exposed to remote clusters over mTLS; apiserver synchronizes local state into it; kvstoremesh synchronizes remote cluster state into the local cluster [K8S-NA-E07].
- `clustermesh.apiserver.kvstoremesh.enabled` defaults to true and is described as deprecated as an option, with KVStoreMesh always enabled once the option is removed [K8S-NA-E07].
- The apiserver service type can be LoadBalancer (recommended), NodePort (needs stable node IPs) or ClusterIP (must be routable between clusters) [K8S-NA-E08]. A boundary-crossing address owned by a load balancer or node is an address-ownership question: how the packet enters, who owns the address, and what happens when that owner fails. When the address comes from Cilium BGP, LB-IPAM or L2 announcements, hand that question to `cilium-external-connectivity-review-agent`.
- All clusters in a mesh form a single trust domain. The checks cannot fully prevent a compromised cluster's control plane from propagating malicious information; connect only mutually trusted clusters with equivalent security postures [K8S-NA-E09]. A mesh between production and a weaker development cluster contradicts that statement.

## Global services and affinity

- A global service is the same name and namespace in each cluster with annotation `service.cilium.io/global: "true"`, which implicitly sets `service.cilium.io/shared: "true"`. Setting `shared: "false"` exposes remote endpoints without sharing local ones [K8S-NA-E10].
- Global NodePort and host-network clients load-balance across remote backends only with `kubeProxyReplacement=true`; for host-namespace clients `socketLB.enabled=true` with `socketLB.hostNamespaceOnly=true` also works [K8S-NA-E11].
- `service.cilium.io/affinity` values are `none` (default), `local` and `remote`. `local` uses remote endpoints only if all local backends are unavailable or unhealthy; `remote` prefers remote [K8S-NA-E12]. The failover claim is therefore only as good as backend health reporting: a local backend that is up but broken keeps traffic local.

## Failure mode that breaks DR claims

By default, if a remote cluster becomes unreachable Cilium retains last-known service information, which can send traffic to stale or unreachable backends. `clustermesh.cacheTTL` defaults to `0s`, meaning the cache is never revoked. Set above zero (for example `15m`) and connectivity not restored in time, Cilium revokes cached data and stops load-balancing to backends in the unreachable cluster; backends resume when connectivity returns [K8S-NA-E13].

Consequences for review:

- With the default, a lost cluster is not removed from load balancing by the mesh; failure detection falls to connection-level behavior and the application.
- With a non-zero TTL, cached data is revoked after the TTL and load-balancing to that cluster then stops [K8S-NA-E13]; a 15m example means up to 15 minutes of stale backends. Compare with the stated recovery objective.
- Neither setting proves that the surviving cluster has capacity or data to serve.

The agent-flag form of the cache TTL is `--clustermesh-cache-ttl`; unset or `0s` never revokes the cache, and the separate `--clustermesh-sync-timeout` bounds the wait for initial remote synchronization (default `1m0s`) [K8S-NA-E16].

## Runtime diagnosis

Runtime evidence and troubleshooting (mesh connectivity and sync state, effective affinity on a node, stale backends after a cluster loss, a timed failure drill) belong to `cilium-dataplane-diagnostics-agent`, whose hypothesis tree "Cross-cluster (ClusterMesh) service unreachable or stale" carries them.

## Handoff boundaries

- `policy-default-local-cluster` and policy that selects endpoints across clusters (label `io.cilium.k8s.policy.cluster`) are owned by `cilium-network-policy-review-agent`. Default behavior changed in 1.19 and policies are not distributed across clusters [K8S-NA-E14]. Mention and hand off only.
- ClusterMesh peer Secret and Gateway API live changes go to `kubernetes-live-network-architecture-mutation-guard-agent`.
- Upgrades, `maxConnectedClusters` and cluster ID changes go to `cilium-lifecycle-readiness-agent` as change-process items; no guard covers Helm changes.
- Egress gateway is incompatible with ClusterMesh [K8S-NA-E15]; egress gateway policy and design are reviewed by `cilium-network-policy-review-agent`.

## Scenario

A regulated insurer runs two clusters and states that if region A is lost, region B absorbs claims-portal traffic through a global service with affinity `local`. The review verifies unique names and IDs, non-overlapping PodCIDRs and mTLS through load balancers. It finds `cacheTTL` unset, so the default `0s` applies [K8S-NA-E13]. When region A is lost, region B clients keep a backend list that includes region A backends. Separately, the database in region B is a read replica, so even correct routing does not serve writes. Finding (high severity): the DR claim is not supported; cross-cluster connectivity is `sanitized user evidence`, while the DR claim itself is `inference` and goes to the open assumptions. Next observation: a timed failure drill run by an authorized operator under the change process, and the owner's decision on `cacheTTL` with its TTL-delay tradeoff.
