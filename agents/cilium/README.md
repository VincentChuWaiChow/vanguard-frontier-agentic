# 🐝 Cilium Agents

<p align="center">
  <span style="font-size:3.5em">🐝</span>
</p>

The Cilium board: a plan-only router and four specialists, each owning one consequential decision. It is deliberately small. Candidates that duplicated an existing agent, needed an unguarded live mutation, or owned no distinct decision were merged, delegated or rejected; the scoring and the rejected alternatives are in [ADR-0006](../../docs/adr/0006-cilium-agent-board.md).

> **Status: proposed, beta.** ADR-0006 is not accepted. An independent pre-acceptance review recommends acceptance only after a maintenance owner and a per-minor refresh budget are named; its findings, the decisions left to the repository owner and the acceptance matrix are in [the review record](../../docs/architecture/cilium-board/07-pre-acceptance-review.md).

## Board

| Agent | Decision owned | Execution tier |
| --- | --- | --- |
| `cilium-maestro-agent` | Which specialists own each decision in a multi-domain request, in what order; it returns a dispatch plan and never spawns agents | static review |
| `cilium-network-policy-review-agent` | Do policy and transport encryption enforce the intended connectivity boundary without unacceptable rollout risk? | static review |
| `cilium-dataplane-diagnostics-agent` | What is the most defensible explanation of the observed datapath behavior, and is capacity adequate? | static review |
| `cilium-external-connectivity-review-agent` | Is traffic crossing the cluster boundary reachable, owned, bounded and failure-isolated as claimed? | static review |
| `cilium-lifecycle-readiness-agent` | Is the lifecycle change ready to enter an authorized change process? | static review |

Every agent loads the shared `cilium-evidence-boundary` skill first and fails closed to `needs-review` without it. No agent applies, upgrades, restarts, captures packets or publishes anything. Every command a skill names carries its class by real behavior (offline [C0] to destructive [C5]), and every upstream fact cites a dated row in the skill's evidence ledger.

## Owned elsewhere

| Request | Owner |
| --- | --- |
| CNI choice, overlay versus native routing as a design, CIDR planning, generic Gateway API, DNS | `kubernetes-network-architecture-review-agent` |
| Istio | `istio-maestro-agent` |
| Runtime detection rules | `falco-runtime-threat-rules-review-agent` |
| Cost and chargeback | `finops-maestro-agent` |
| Control evidence lineage, incident recurrence | `atlassian-control-evidence-lineage-agent`, `atlassian-incident-prevention-agent` |

## Live changes

Live-guard agents for Cilium resources live in `agents/kubernetes/` because they operate at the Kubernetes API layer. The board names them; it never dispatches them. A request to execute a change that no guard owns is gated with no dispatch at all and handed to the human change process; a review of the same change still reaches its specialist. `kubernetes-live-network-policy-guard-agent` reads the Cilium policy, external-connectivity and evidence-boundary skills as its pre-write checklist; its own contract governs execution.

| Change | Path |
| --- | --- |
| CiliumNetworkPolicy, CiliumClusterwideNetworkPolicy, NetworkPolicy, CiliumEgressGatewayPolicy | `kubernetes-live-network-policy-guard-agent` |
| ClusterMesh peer Secret, Gateway API resources | `kubernetes-live-network-architecture-mutation-guard-agent` |
| BGP, LB-IPAM, L2 announcements, Helm values, upgrades, CNI migration | no guard exists: human change process |

All verdicts use the structured response in [`docs/evidence-output-spec.md`](../../docs/evidence-output-spec.md).

## Verification

| Layer | What runs | What it proves |
| --- | --- | --- |
| Structure and safety | `npm run validate:cilium-board` (rules CB01–CB12) | Every command classed and plausible for its verb, read-only adapters, shared companion bundled with every agent and install role that uses a Cilium skill, canonical contract headings, fresh adapters |
| Provenance | `npm run validate:skill-references` | Every upstream claim cites a ledger row on an allow-listed official host |
| Routing | `tests/fixtures/cilium-maestro-routing/`, graded by `npm run validate:maestro-routing` | A keyword router's routes and live-guard gating, including adversarial phrasings; not proof that a model follows the routing table |
| Behavior | `tests/fixtures/cilium-board-evals/` | 15 adversarial scenarios graded once, with the same model family as runner and grader; weak evidence |

Nothing here has been tested against a live cluster.

## Install

```bash
# The whole board
npx vfa-export-agents --platform claude-code --provider cilium --repo .

# All Kubernetes network agents, including the live guards
npx vfa-export-agents --platform claude-code --role kubernetes-network-engineer --repo .
```
