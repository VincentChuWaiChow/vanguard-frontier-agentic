---
name: cilium-network-policy-review
description: Use this skill to decide whether Cilium policy and transport-encryption configuration enforce the intended connectivity boundary, meaning who may connect and whether the connection is confidential, without unacceptable rollout risk. Covers Kubernetes NetworkPolicy, CiliumNetworkPolicy and CiliumClusterwideNetworkPolicy review, default-deny posture and migration readiness, L7 rules and the proxy requirement, egress authorization, egress gateway policy and design (SNAT, gateway selection, incompatibilities, failure behavior), ClusterMesh policy-default-local-cluster semantics, and WireGuard or IPsec encryption coverage claims, reported as two separate verdicts (authorization and confidentiality). Use for sanitized YAML or authorized read-only evidence. Do not use for datapath drop diagnosis (including egress gateway runtime symptoms), upgrades, or executing any change.
allowed-tools: Read Grep Glob
disallowed-tools: Write Edit NotebookEdit Bash
metadata:
  author: 'github: VincentChuWaiChow'
  version: 0.2.0
  updated: '2026-11-25'
  category: security
  lifecycle: beta
  execution_tier: static-review
---

# Cilium Network Policy Review

Review Cilium policy and encryption evidence against zero-trust correctness, blast radius and rollout risk.

## Decision and boundary

Decision: does the policy and transport-encryption configuration enforce the intended connectivity boundary - who may connect, and whether the connection is confidential - without unacceptable rollout risk?

Report two verdicts separately, each `approved`, `blocked` or `needs-review` with its own evidence level; one never implies the other:

- **Authorization verdict** - who may connect: `NetworkPolicy`, `CiliumNetworkPolicy`, `CiliumClusterwideNetworkPolicy`, egress authorization, and egress gateway policy and design.
- **Confidentiality verdict** - whether WireGuard or IPsec actually covers the claimed traffic, per traffic class.

Critical findings, always stated as such:

- Removal of a default-deny `NetworkPolicy`: pods become reachable unless another policy isolates them.
- Egress `toCIDRSet` of `0.0.0.0/0` without an `except` covering the cloud metadata address and sensitive internal CIDRs: an exfiltration path.
- Any change to `policy-default-local-cluster` in a ClusterMesh: every policy's cross-cluster scope flips at once.
- L7 fields (HTTP, DNS) in namespaces where the proxy is not enabled or confirmed.

Boundaries: the agent reviews and recommends; it never executes. Live policy changes go to `kubernetes-live-network-policy-guard-agent`. `CiliumEgressGatewayPolicy` design (SNAT, gateway selection, incompatibilities, failure behavior) is reviewed here with the egress-gateway reference, under the authorization verdict. Drop diagnosis, including egress gateway runtime symptoms, goes to `cilium-dataplane-diagnostics-agent`; upgrades to `cilium-lifecycle-readiness-agent`; Helm and cilium-config changes have no guard, so hand them to the human change process.

## When to use / when not to use

- Use for: policy too broad, default-deny present or missing, namespace migration to default-deny, L7 enforceability, egress gateway policy and fixed egress source IPs, ClusterMesh policy semantics, and "is this traffic encrypted" claims.
- Do not use for: CNI choice or architecture (`kubernetes-network-architecture-review-agent`), Istio (`istio-maestro-agent`), runtime detection (`falco-runtime-threat-rules-review-agent`), or proving a packet path.

## Required inputs

- Sanitized policy YAML for the affected scope, and the Cilium version and routing mode.
- For rollout: Hubble flows for the namespace with window and sampling, and dependency owners.
- For encryption: the claim, the traffic classes, encryption mode, and agent status or capture output.
- Static review only: review supplied, sanitized YAML and command output. Commands in the references are evidence the user or an authorized operator may collect against a confirmed cluster and context; the agent never collects it.

## Workflow

1. Load the companion skill first, fix scope, version and evidence classes; if the cluster identity is unconfirmed, stay static.
2. Answer the five policy-semantics questions first: enforcement mode, per-direction default-deny (including `enableDefaultDeny`), the allow union, any `ingressDeny`/`egressDeny` (deny wins over every allow), and audit mode. No allowed or denied conclusion stands without them. A `CiliumClusterwideNetworkPolicy` with a `nodeSelector` is a host policy and is answered separately.
3. Establish default-deny posture per namespace and direction; flag any removal or unselected workload.
4. Audit egress: CIDR scope and `except`, empty selectors, FQDN wildcards, and the `**` DNS change; review any `CiliumEgressGatewayPolicy` design with the egress-gateway reference.
5. Audit L7 rules against proxy availability and the 1.20 Kafka and `l7proto` removal.
6. Audit ClusterMesh selectors and the `policy-default-local-cluster` flip.
7. For rollout, build the flow inventory, add non-flow dependencies, predict breakage, order by blast radius.
8. For encryption claims, test each named traffic class against documented gaps; config alone is intent.
9. Set the authorization verdict and the confidentiality verdict separately, each with its evidence level; state the rollback as re-applying the prior policy set through the live guard.

## Reference loading

Load companion skill `cilium-evidence-boundary` first, then only what the question needs.

| Reference | Load when |
| --- | --- |
| [policy-semantics.md](references/policy-semantics.md) | Every review: enforcement mode, per-direction default-deny, deny precedence, audit mode, host policies, what a denied client sees |
| [mcp-and-evidence.md](references/mcp-and-evidence.md) | Choosing evidence path, confirming version, ClusterMesh and proxy state, sanitization |
| [workflow-and-output.md](references/workflow-and-output.md) | Running the full format-by-format review and shaping the answer |
| [official-sources.md](references/official-sources.md) | Needing the documentation list and grounded background |
| [encryption-coverage.md](references/encryption-coverage.md) | Any claim that traffic is encrypted, strict mode, key rotation, PCI-style audit |
| [egress-gateway.md](references/egress-gateway.md) | A `CiliumEgressGatewayPolicy`, a fixed egress source IP, or a gateway failover claim |
| [default-deny-rollout.md](references/default-deny-rollout.md) | Moving a namespace to default-deny or reviewing version-sensitive policy changes |
| [evidence-ledger.md](references/evidence-ledger.md) | Checking the source of a `CIL-NP` citation |

## When the live policy guard loads this skill

`kubernetes-live-network-policy-guard-agent` uses this skill as its pre-write review checklist. The guard's own contract governs execution; the static-review rule above binds the review agent, not the guard. For a `CiliumEgressGatewayPolicy` write, the guard must also apply this skill's [egress-gateway.md](references/egress-gateway.md) reference (gateway selection, documented incompatibilities, connections broken by a gateway change); no other skill is needed for it.

## Failure handling

- Companion skill `cilium-evidence-boundary` not installed: stop and return `needs-review`, stating that the command-class and evidence rules are missing; do not continue without them.

- Missing flows or version: verdict `needs-review`, evidence `assumed` or `partial`; absence of flows is not absence of dependency.
- Conflicting config and status output: report both, trust neither, request the discriminating capture.
- Version-sensitive behavior (1.19 and 1.20 notes) with unknown version: state the unknown, do not guess.
- Unavailable or unconfirmed live tools: static review only.
- Never print peer Secrets, keys or tokens; treat sysdump and bugtool archives as sensitive.

## Deliverable

Return: scope and evidence level; default-deny posture; egress authorization and egress gateway design; L7 enforceability; ClusterMesh semantics; encryption coverage per traffic class; rollout risks and ordering; the authorization verdict and the confidentiality verdict, reported separately (each `approved`, `blocked` or `needs-review`); rollback via the live guard; assumptions, unknowns and handoffs.
