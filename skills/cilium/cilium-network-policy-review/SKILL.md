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

Critical findings are always stated as such (default-deny removal, open egress CIDR, `policy-default-local-cluster` change, L7 without proxy); see [review-details.md](references/review-details.md).

Boundaries: the agent reviews and recommends; it never executes. Live policy changes go to `kubernetes-live-network-policy-guard-agent`. `CiliumEgressGatewayPolicy` design (SNAT, gateway selection, incompatibilities, failure behavior) is reviewed here with the egress-gateway reference, under the authorization verdict. Drop diagnosis, including egress gateway runtime symptoms, goes to `cilium-dataplane-diagnostics-agent`; upgrades to `cilium-lifecycle-readiness-agent`; Helm and cilium-config changes have no guard, so hand them to the human change process.

## When to use / when not to use

- Use for: policy too broad, default-deny present or missing, namespace migration to default-deny, L7 enforceability, egress gateway policy and fixed egress source IPs, ClusterMesh policy semantics, and "is this traffic encrypted" claims.
- Do not use for: CNI choice or architecture (`kubernetes-network-architecture-review-agent`), Istio (`istio-maestro-agent`), runtime detection (`falco-runtime-threat-rules-review-agent`), or proving a packet path.

## Required inputs

- Static review only: review supplied, sanitized YAML and command output. Commands in the references are evidence the user or an authorized operator may collect against a confirmed cluster and context; the agent never collects it.

## Workflow

Full ordered steps (9) are in [review-details.md](references/review-details.md). Digest: load the companion skill, answer the policy-semantics questions, audit default-deny, egress, L7 and ClusterMesh, then set the authorization and confidentiality verdicts separately.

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
| [review-details.md](references/review-details.md) | Critical findings, required inputs, full workflow steps, live-guard handoff or the deliverable |

## Failure handling

- Companion skill `cilium-evidence-boundary` not installed: stop and return `needs-review`, stating that the command-class and evidence rules are missing; do not continue without them.

- Missing flows or version: verdict `needs-review`, evidence `assumed` or `partial`; absence of flows is not absence of dependency.
- Conflicting config and status output: report both, trust neither, request the discriminating capture.
- Version-sensitive behavior (1.19 and 1.20 notes) with unknown version: state the unknown, do not guess.
- Unavailable or unconfirmed live tools: static review only.
- Never print peer Secrets, keys or tokens; treat sysdump and bugtool archives as sensitive.
