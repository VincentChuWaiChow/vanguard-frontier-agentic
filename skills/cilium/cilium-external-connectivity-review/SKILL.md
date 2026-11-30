---
name: cilium-external-connectivity-review
description: Review whether traffic that crosses the cluster boundary through Cilium BGP Control Plane, LB IPAM or L2 announcements is reachable, correctly owned, bounded and failure-isolated as claimed. Use for load balancer VIP reachability, address-pool ownership and announcing-node failure on an already chosen design. Static review of supplied manifests, status output and peer-side evidence only. Do not use for egress gateway policy or design (cilium-network-policy-review), ClusterMesh architecture or resilience (kubernetes-network-architecture-review), runtime diagnosis (cilium-dataplane-diagnostics), lifecycle changes, or to run any command.
allowed-tools: Read Grep Glob
disallowed-tools: Write Edit NotebookEdit Bash
metadata:
  author: 'github: VincentChuWaiChow'
  version: 0.1.0
  updated: '2026-11-25'
  category: networking
  lifecycle: beta
  execution_tier: static-review
---
# Cilium External Connectivity Review
Verify that a claimed Cilium boundary-crossing design reaches its destination, has one owner per address, stays inside its blast radius, and survives the failure of the node or cluster that owns the address.
## Decision and boundary
Is traffic that crosses the cluster boundary reachable, correctly owned, bounded and failure-isolated as claimed?
For every boundary flow answer three questions: (a) how does the packet leave or enter, (b) who owns the address it uses, (c) what happens when the node or cluster that owns that address fails.
Core rule: BGP route advertisement is control plane, not datapath reachability. A healthy session never proves end-to-end connectivity [CIL-EX-E19].
Scope is BGP Control Plane, LB IPAM and L2 announcements. Egress gateway policy and design (SNAT, IP ownership, gateway selection, failure behavior) and egress authorization go to `cilium-network-policy-review-agent`, as do encryption of these paths and `policy-default-local-cluster` semantics. ClusterMesh architecture and resilience, choice of multi-cluster technology and CIDR planning go to `kubernetes-network-architecture-review-agent`. Runtime diagnosis of egress gateway, ClusterMesh and datapath symptoms goes to `cilium-dataplane-diagnostics-agent`. Upgrade, rollback and BGPv1 migration go to `cilium-lifecycle-readiness-agent`.
No live guard covers BGP CRDs, Helm values or cilium-config. Every BGP change is a human change-process handoff; this skill never proposes executing one. Peer-side router state is usually outside the evidence, so expect `needs-review` more often than in other Cilium reviews.
## When to use / when not to use
Use for BGP advertisements, LB IPAM pools and L2 announcement policies. Do not use for pod-to-pod policy intent or egress gateway policies (`cilium-network-policy-review-agent`), ClusterMesh designs and failover claims (`kubernetes-network-architecture-review-agent`), datapath drop diagnosis (`cilium-dataplane-diagnostics-agent`) or generic Gateway API and DNS design.
## Required inputs
Cilium version and Helm values for kube-proxy replacement, masquerade and routing mode; rendered BGP, pool and L2 CRDs; Service manifests with traffic policies; node labels; peer router config or state; the failure claim to test. Missing fields lower `evidence_level` and mark affected conclusions `needs-review`.
## Workflow
1. Inventory boundary flows. For each, record direction, mechanism (BGP or L2) and the answers to (a), (b) and (c) above; leave unknowns as unknowns. Route egress gateway and ClusterMesh flows to their owners named above.
2. Gate on version and feature state. A BGPv1 `CiliumBGPPeeringPolicy` is removed in 1.19 [CIL-EX-E13]; LB pool `v2alpha1` is deprecated [CIL-EX-E23]; L2 announcements are beta [CIL-EX-E24]. Hand lifecycle questions off.
3. Resolve address ownership. Map each VIP or pod CIDR to exactly one owner: pool overlap, sharing keys and selector-less pools [CIL-EX-E21] [CIL-EX-E22], L2 lease holder [CIL-EX-E25].
4. Separate control plane from datapath. Session state, advertised routes and leases are claims about intent; require evidence of peer routing, firewall paths and traffic-policy behavior before accepting reachability [CIL-EX-E15].
5. Walk failure cases per owner: node down, agent restart, announcing-node loss. Compare timers (graceful restart, hold time, lease duration) with the stated recovery objective [CIL-EX-E17] [CIL-EX-E25].
6. Bound the blast radius: which services a pool can allocate to, which nodes advertise or announce an address, what a retained advertisement keeps attracting.
7. Check incompatible combinations (L2 with eTP Local, KPR requirements) [CIL-EX-E27] [CIL-EX-E24].
8. Assign handoffs and the verdict. `approved` means no blocking condition seen in a bounded review, never execution consent. Unproven failover claims (for example sub-default L2 failover) stay `needs-review`.
## Reference loading
Load companion skill `cilium-evidence-boundary` first for command classes, evidence classes, verdict vocabulary, flow telemetry and sensitive-collection rules. Then load only the active branch.

| Reference | Load when |
| --- | --- |
| [bgp-control-plane.md](references/bgp-control-plane.md) | Sessions are Established but a VIP is unreachable, or BGP resilience is claimed. |
| [lb-ipam-and-l2-announcements.md](references/lb-ipam-and-l2-announcements.md) | Service IPs come from pools or are announced by ARP/NDP. |
| [evidence-ledger.md](references/evidence-ledger.md) | Verify a version-sensitive claim or an UNVERIFIED item. |

## Failure handling
Missing peer-side evidence: report the claim as `assumption`, not `observed`. Unknown Cilium version: state which version-gated facts could not be applied. Conflicting data (session Established but traffic fails): keep both and name the discriminating observation. Unavailable tools: all commands are evidence the user or an authorized operator collects; none are run by this review. Egress gateway or ClusterMesh in the request: hand that part to its owner named above with the evidence supplied so far, and review only the BGP, LB IPAM and L2 parts here.
## Deliverable
Per boundary flow: answers to (a), (b), (c); verdict; `evidence_level`; claims classed `observed`, `derived`, `assumption` or `unknown`; one counterexample per consequential finding; the next discriminating observation with its command class; handoffs by agent id. State plainly that nothing was tested and that this is not certification.
