---
layout: default
title: "ADR-0006: A Four-Specialist Cilium Board With Classified Commands and Ledger-Backed Claims"
permalink: /docs/adr/0006-cilium-agent-board/
---

# ADR-0006: A Four-Specialist Cilium Board With Classified Commands and Ledger-Backed Claims

## Status

Conditionally accepted (2026-11-30) by the repository owner as a measured beta (decision D-3). It becomes Accepted once the remaining condition is met: an independent review of the commit that implements D-1 and D-2 comes back clean. D-1 and D-2 are implemented in this pull request. Merge still needs the owner's final approval. Proposed 2026-11-25; revised 2026-11-30 under the owner's architecture direction.

The supporting design record (reconnaissance, capability matrix, pain register, opportunity scores, contracts, threat model, value model, red team, pre-acceptance review) is `docs/architecture/cilium-board/` in the repository (cited by path: the documentation site excludes `docs/architecture/`). It is a dated record and authorizes nothing. Where it conflicts with this ADR, this ADR wins; the owner direction and the decisions still open are in `07-pre-acceptance-review.md`.

## Context

A brief asked for an enterprise Cilium board of specialist agents and proposed thirteen role hypotheses plus twelve non-obvious opportunities. The repository already had one Cilium policy agent and skill, a Kubernetes network architecture agent covering CNI choice and topology, a Kubernetes maestro, Istio and agentic boards, Kubernetes live guards for policy and some architecture resources, and Atlassian authoring skills behind a live-write guard (ADR-0005).

Four findings decided the shape:

1. **CNI modernization, Gateway API design and multi-cluster architecture are already owned** by `kubernetes-network-architecture-review-agent`. A Cilium copy would split one decision between two owners.
2. **BGP Control Plane, LB-IPAM, L2 announcements, Helm upgrades and CNI migration have no reviewer and no live guard.** The gap is real, and it also means the board must not propose executing any of them.
3. **Every Cilium specialist needs the same evidence rules**: what Hubble flows can prove, how a command's risk is judged, how a collection is targeted, what a verdict means. Restating them per skill would create four drifting copies.
4. **Cilium behavior is version-sensitive at the minor level, and managed offerings diverge from upstream**: 1.19 removed BGP v1 and changed the ClusterMesh policy default; 1.20 removed Kafka-aware policy and raised the Gateway API floor; GKE, AKS and EKS each restrict which Cilium APIs and settings are supported. Claims without a version, a distribution and a source go stale or wrong silently.

## Decision

1. **Board: four review specialists and no Cilium router.** Each specialist owns one decision, and no decision has two owners:
   - `cilium-network-policy-review-agent`: who may connect, covering NetworkPolicy, CiliumNetworkPolicy, CiliumClusterwideNetworkPolicy, egress authorization and egress gateway policy and design (the **authorization verdict**); and, reported separately and never inferred from it, which of the claimed traffic WireGuard or IPsec actually encrypts (the **confidentiality verdict**). Encryption stays here; no encryption agent is created.
   - `cilium-dataplane-diagnostics-agent`: what explains the observed datapath behavior, including capacity and the runtime failures of egress gateway and ClusterMesh.
   - `cilium-external-connectivity-review-agent`: are BGP, LB-IPAM and L2 announcements reachable, owned, bounded and failure-isolated as claimed?
   - `cilium-lifecycle-readiness-agent`: is an upgrade, migration, disruptive change or advisory remediation ready for an authorized change process?

   ClusterMesh architecture and resilience belong to the existing `kubernetes-network-architecture-review-agent`, whose skill holds that reference. Each moved reference lives in exactly one skill; no reference is duplicated.
2. **Routing reuses the Kubernetes maestro.** `kubernetes-maestro-agent` routes single-owner Cilium work straight to the specialist and, when the owner is unclear or several Cilium decisions are involved, loads the reusable `cilium-review-routing` skill. That skill keeps bounded dispatch (at most four owners), evidence minimization, verdict precedence (a confirmed `blocked` stands; otherwise a `needs-review` stands; `approved` only when every required decision is approved) and the live-guard restriction. It adds no orchestration layer, and the board has no maestro of its own.
3. **Shared skill `cilium-evidence-boundary`** is the single owner of claim classes, command classification and collection targeting, flow-telemetry limits, managed-distribution applicability, verdicts and the Jira and Confluence handoff. Every Cilium agent, the Kubernetes maestro and the policy live guard declare it in `companion_skills`, so export bundles it.
4. **Commands are classified by behavior and targeted explicitly.** Six classes, from offline analysis to destructive, are written wherever a command appears. `cilium connectivity test` is an active diagnostic because it creates workloads; the upgrade preflight is a mutation because it creates a DaemonSet and Deployment; `cilium sysdump` is privileged and sensitive collection. Every collection names its cluster context, its namespace or a `[cluster-scoped: <reason>]` justification, and a bounded telemetry window, and the operator redacts secrets and personal data before an excerpt leaves the cluster. An all-namespaces read without a justification is rejected.
5. **No live operator, no new guard and no automatic dispatch to a guard.** CiliumNetworkPolicy, CiliumClusterwideNetworkPolicy, NetworkPolicy and CiliumEgressGatewayPolicy changes are named for `kubernetes-live-network-policy-guard-agent`. ClusterMesh peer Secret changes and changes to Gateway API **resource instances** (Gateway, HTTPRoute, GRPCRoute, TLSRoute, ReferenceGrant) are named for `kubernetes-live-network-architecture-mutation-guard-agent`; that guard refuses CRD operations, so installing or changing any CustomResourceDefinition, the Gateway API CRDs included, has no guard. Guards are reached only in live-guard-gate mode after explicit human confirmation. BGP, LB-IPAM, L2 announcement, Helm, `cilium-config`, CRD, upgrade, migration and key-rotation changes go to the human change process, and no agent proposes executing them.
6. **Every material upstream or provider claim cites a dated ledger row** in the owning skill's `references/evidence-ledger.md`, through the repository's existing ledger gate. Managed-distribution rows cite the provider's own documentation for GKE Dataplane V2, AKS Azure CNI powered by Cilium and EKS. Upstream behavior is never generalized to a managed offering; where the provider is silent, the claim is `unknown` and the conclusion `needs-review`.
7. **Existing infrastructure is reused; nothing new is added.** Reused unchanged: the evidence-output verdict vocabulary, the ledger gate, the agentic-board harness renderer, the Kubernetes maestro and its routing grader, and the existing live guards. The `agentic-board-protocol` envelope is **not** adopted by any Cilium contract: specialists return the evidence-output response, and the human is the bridge to Atlassian. No schema is added. The existing gate `validate:cilium-board` is extended. It enforces command classification and targeting, `text`-only fences, the shared companion, no mutating tier, the canonical `AGENT.md` sections, adapter freshness, read-only grants, and that the Kubernetes maestro's routing taxonomy covers every Cilium specialist and lists every applicable live guard. The Kubernetes maestro routing fixture is extended in place with direct, ambiguous, cross-domain, conflicting-ownership and unauthorized-mutation cases, graded by the existing `evaluate()`. One optional, backward-compatible taxonomy key gates a mutation that no guard owns with an empty route.
8. **Least privilege per harness, the maestro included (owner decision D-2).** The four specialists and `kubernetes-maestro-agent` hold read and search tools only. This is enforced at runtime on Claude Code and Copilot, and on Gemini CLI per its documentation. It is partial on Cursor (`readonly`) and Codex (shell tool disabled), and prompt-only on Kiro. No agent holds a dispatch tool. In Claude Code an `Agent(type)` list is ignored when the agent runs as a subagent, and Copilot's `agent` alias names no target, so a dispatch grant would reach the live guards and specialists that carry no grant of their own. The maestro therefore returns a dispatch plan, and the caller dispatches; a live guard is invoked only by a person after human confirmation. Where enforcement is partial or prompt-only, supported use is offline review of sanitized, credential-free evidence. Gate rule CB10 enforces the grants, with built-in negative cases. The per-harness table is in `agents/cilium/README.md`, and its sources are in `docs/execution-tiers.md`.
9. **Freshness is explicit and owned (owner decision D-1).** Upstream rows apply to the Cilium minor they were verified against (1.20). A newer observed minor, a provider page that has changed, or a row that is not `VERIFIED` makes dependent conclusions `needs-review`. The repository owner is accountable, and maintenance may be AI-assisted. The budget is at most 3 engineer-days per Cilium minor, within 30 days, refreshing only the references the release affects. Security advisories are handled by their risk, independently of releases. No new maintenance infrastructure is added. Details are in `skills/cilium/README.md`.

## Rejected alternatives

| Alternative | Why rejected |
| --- | --- |
| One agent per Cilium feature area (the brief's thirteen roles) | Five had no distinct decision once existing owners were counted; distinctness is a hard gate, not a weight |
| A Cilium maestro agent | A second orchestration layer over the Kubernetes maestro; the routing rules are a skill the existing maestro loads (owner direction O-2) |
| A Cilium network-architecture agent, or ClusterMesh design in a Cilium skill | Duplicates `kubernetes-network-architecture-review-agent` (owner direction O-1) |
| Egress gateway design in the external-connectivity specialist | Splits egress between two owners; policy owns who may leave and through which gateway (owner direction O-1) |
| A Hubble observability agent | Every specialist must judge its own telemetry; a separate agent adds a mandatory hop. Kept as the shared skill's flow-telemetry rules |
| Separate encryption and performance agents | Same users and evidence as policy and dataplane respectively; merged. Encryption keeps its own verdict instead (owner direction O-3) |
| A Tetragon runtime-correlation agent | Separate project with no reference, fixture or guard here; deferred to a runtime-security board |
| A Cilium live operator for BGP, Helm or upgrades | No guard exists; convenience does not justify an unguarded mutation path |
| A Cilium-specific handoff schema or adopting the `agentic-board-protocol` envelope | The evidence-output response expresses everything found so far; an envelope would add a protocol no consumer reads |
| Naming the routing skill `cilium-maestro` | The fixture seed generator discovers `*-maestro` skills and would overwrite the hand-curated fixtures |

## Consequences

- The board answers more often with `needs-review` than a generalist would, by design: missing versions, distributions, peer-router state and telemetry coverage are named instead of assumed.
- Maintenance is concentrated and periodic: affected ledgers are refreshed at each Cilium minor release within the confirmed budget, starting with the lifecycle skill, and managed-distribution rows whenever a provider page changes. The stale rule catches what the budget misses.
- The Kubernetes maestro now carries Cilium routing, so its routing fixture covers the board. It no longer dispatches by itself on any harness: the caller runs its dispatch plan. This changes behaviour for every Kubernetes route, Cilium or not, and is the price of a boundary that delegation cannot bypass.
- Green gates and prompt compliance prove file consistency, not production safety. Nothing has been tested against a live cluster.

## Verdict

The original self-assessment (CONDITIONALLY READY) is superseded by the independent pre-acceptance review, the owner direction and the owner decisions D-1 to D-3 in `docs/architecture/cilium-board/07-pre-acceptance-review.md`. The status is **conditionally accepted** as a measured beta.
