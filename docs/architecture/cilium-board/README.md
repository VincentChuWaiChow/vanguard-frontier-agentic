---
layout: default
title: "Cilium Board: Design Record"
permalink: /docs/architecture/cilium-board/
---

# Cilium Board — Design Record

> Status: **BUILT — the board is in the catalog.** Decision: [ADR-0006](../../adr/0006-cilium-agent-board.md).
> These documents are the design record, corrections included. Where implementation or review
> proved a plan decision wrong, the affected section says so in place.

## Executive verdict

- **Four specialists, not thirteen, and no Cilium router.** Each owns one decision: who may
  connect, including egress gateway design, with a separate confidentiality verdict for
  encryption; datapath explanation (including capacity and egress gateway and ClusterMesh runtime
  failures); BGP, LB-IPAM and L2 announcement reachability; and lifecycle readiness (upgrades,
  migration, disruptive changes, advisories). The existing Kubernetes maestro routes them through
  the `cilium-review-routing` skill, and ClusterMesh architecture stays with
  `kubernetes-network-architecture-review-agent`. The plan-only router and the five-subsystem
  boundary specialist in the original plan were removed by the owner's direction of 2026-11-30
  ([07 §15](./07-pre-acceptance-review.md#15-owner-architecture-direction-2026-11-30)).
- **Eight brief candidates were eliminated or merged.** CNI modernization and Gateway API are
  already owned by `kubernetes-network-architecture-review-agent`. Hubble, encryption,
  performance and ClusterMesh were merged into stronger owners. Tetragon was deferred.
  The twelve non-obvious opportunities were each traced to an existing owner, a merge, or a
  deterministic tool; none needed its own agent.
- **The most valuable gap was not in the brief's framing.** Cilium BGP, LB-IPAM, L2
  announcements, Helm upgrades and CNI migration have no reviewer and no live guard. The board
  reviews them and hands every change to the human change process.
- **One shared skill owns the rules that make answers trustworthy**: command classes by real
  behavior, what Hubble telemetry can and cannot prove, the verdict vocabulary, and the handoff
  to the existing Jira and Confluence authoring skills.
- **Every upstream claim is cited** to a dated, status-labeled ledger row, and a new gate fails
  the build on an unclassified command, a stale adapter, a mutating tier or a missing route.
- **Superseded verdict.** The builder's CONDITIONALLY READY was replaced by the independent
  pre-acceptance review: RECOMMEND ACCEPTANCE AFTER SPECIFIED REMEDIATION, with two
  critical errors fixed, a live-guard regression found and fixed, and owner decisions open. See
  [07](./07-pre-acceptance-review.md).

## Documents

| File | Contents |
| --- | --- |
| [01-recon-capability-and-pain.md](./01-recon-capability-and-pain.md) | Repository archaeology, capability matrix, pain register |
| [02-opportunity-scoring.md](./02-opportunity-scoring.md) | Scoring model and its corrections, all 25 candidates, dispositions |
| [03-board-contracts-and-orchestration.md](./03-board-contracts-and-orchestration.md) | Board, ownership matrix, contract standard, skill architecture, orchestration, Atlassian loop, fixture |
| [04-threat-model-and-governance.md](./04-threat-model-and-governance.md) | Posture, separation of duties, mutation boundary, threat register |
| [05-value-model-and-kpis.md](./05-value-model-and-kpis.md) | Value and cost models, KPI framework, disconfirming signals |
| [06-red-team-and-release-readiness.md](./06-red-team-and-release-readiness.md) | Builder's adversarial review, residual risks, roadmap (verdict superseded by 07) |
| [07-pre-acceptance-review.md](./07-pre-acceptance-review.md) | Independent pre-acceptance review: findings P0 to P4, sensitivity, behavioral evals, acceptance matrix, decisions for the owner, verdict; §15 records the owner's architecture direction and what was built for it |

## How the work was done

Recon by Haiku subagents with file:line citations; primary-source research by Sonnet subagents
against docs.cilium.io, github.com/cilium and Context7, with load-bearing claims re-verified by
the orchestrator through Context7 against the 1.20.4 source documentation; reference prose by
Sonnet writers bound to those fact sheets; agent contracts, routing, gates and fixtures by the
orchestrator; an independent Sonnet refuter checked every reference claim against the fact
sheets before release.
