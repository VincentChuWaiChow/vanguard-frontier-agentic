# 🐝 Cilium Agents

<p align="center">
  <span style="font-size:3.5em">🐝</span>
</p>

The Cilium board: four review specialists, each owning one consequential decision, and one shared evidence-boundary skill. Cross-domain Cilium requests are routed by the existing `kubernetes-maestro-agent`, which loads the `cilium-review-routing` skill; the board adds no router of its own. Candidates that duplicated an existing agent, needed an unguarded live mutation, or owned no distinct decision were merged, delegated or rejected; the scoring and the rejected alternatives are in [ADR-0006](../../docs/adr/0006-cilium-agent-board.md).

> **Status: proposed, beta.** ADR-0006 is not accepted. The owner's architecture direction, the decisions still open and the acceptance matrix are in [the review record](../../docs/architecture/cilium-board/07-pre-acceptance-review.md).

## Board

| Agent | Decision owned | Execution tier |
| --- | --- | --- |
| `cilium-network-policy-review-agent` | Who may connect, including egress gateway policy and design (authorization verdict), and, separately, whether WireGuard or IPsec keeps the claimed traffic confidential (confidentiality verdict) | static review |
| `cilium-dataplane-diagnostics-agent` | What is the most defensible explanation of the observed datapath behavior, including egress gateway and ClusterMesh runtime failures, and is capacity adequate? | static review |
| `cilium-external-connectivity-review-agent` | Are BGP, LB-IPAM and L2 announcements reachable, owned, bounded and failure-isolated as claimed? | static review |
| `cilium-lifecycle-readiness-agent` | Is the lifecycle change ready to enter an authorized change process? | static review |

Every agent loads the shared `cilium-evidence-boundary` skill first and fails closed to `needs-review` without it. No agent applies, upgrades, restarts, captures packets or publishes anything. Every command a skill names carries its class by real behavior (offline [C0] to destructive [C5]) and its target (cluster context, namespace or a cluster-scoped justification, bounded window), and every upstream fact cites a dated row in the skill's evidence ledger. On GKE, AKS or EKS, upstream facts apply only where the provider's own documentation confirms them.

## Routing

`kubernetes-maestro-agent` routes single-owner Cilium work straight to the specialist and loads `cilium-review-routing` when the owner is unclear or several Cilium decisions are involved. The skill bounds dispatch to four owners, minimizes the evidence each owner receives, sets verdict precedence (`blocked` outranks `needs-review`, which outranks `approved`), and never permits dispatching a live guard. Regression cases for direct, ambiguous, cross-domain, conflicting-ownership and unauthorized-mutation requests are in `tests/fixtures/kubernetes-maestro-routing/`.

## Owned elsewhere

| Request | Owner |
| --- | --- |
| ClusterMesh architecture and resilience, CNI choice, overlay versus native routing as a design, CIDR planning, generic Gateway API, DNS | `kubernetes-network-architecture-review-agent` |
| Istio | `istio-maestro-agent` |
| Runtime detection rules | `falco-runtime-threat-rules-review-agent` |
| Cost and chargeback | `finops-maestro-agent` |
| Control evidence lineage, incident recurrence | `atlassian-control-evidence-lineage-agent`, `atlassian-incident-prevention-agent` |

## Live changes

Live-guard agents for Cilium resources live in `agents/kubernetes/` because they operate at the Kubernetes API layer. The board names them and never dispatches them; the maestro reaches one only in live-guard-gate mode, after explicit human confirmation. A request to execute a change that no guard owns is gated with no dispatch at all and handed to the human change process; a review of the same change still reaches its specialist. `kubernetes-live-network-policy-guard-agent` reads the Cilium policy and evidence-boundary skills as its pre-write checklist; its own contract governs execution.

| Change | Path |
| --- | --- |
| CiliumNetworkPolicy, CiliumClusterwideNetworkPolicy, NetworkPolicy, CiliumEgressGatewayPolicy | `kubernetes-live-network-policy-guard-agent` |
| ClusterMesh peer Secret, Gateway API resource instances (not their CRDs) | `kubernetes-live-network-architecture-mutation-guard-agent` |
| BGP, LB-IPAM, L2 announcements, Helm values, any CRD, upgrades, CNI migration | no guard exists: human change process |

All verdicts use the structured response in [`docs/evidence-output-spec.md`](../../docs/evidence-output-spec.md).

## What each harness enforces

Read-only is enforced at runtime only where the harness removes tools. Everywhere else it is a prompt-level instruction that a model can ignore. Per-harness sources are in [`docs/execution-tiers.md`](../../docs/execution-tiers.md#harness-tool-grants-must-match-the-declared-tier).

| Harness | Cilium specialists | `kubernetes-maestro-agent` (routing consumer) |
| --- | --- | --- |
| Claude Code | Runtime: `tools: "Read, Grep, Glob"` | Prompt only: no `tools` field, so it inherits every tool |
| GitHub Copilot | Runtime: read and search tools only | Prompt only: no `tools` field |
| Gemini CLI | Runtime per vendor docs (not tested here): `read_file`, `grep_search`, `glob`, `list_directory` | Prompt only: no `tools` field |
| Cursor | Partial: `readonly: true` restricts file edits and state-changing shell commands | Prompt only |
| Codex | Partial: `features.shell_tool = false` removes the shell; `sandbox_mode` is not enforced for a custom agent | Prompt only: `sandbox_mode = "read-only"` is not enforced |
| Kiro IDE, Kiro CLI | Prompt only: no tool grant exists | Prompt only |

Where a row says "prompt only", the supported use is offline review of sanitized evidence the user supplies. Do not run that agent in a session that holds cluster credentials. A skill's `disallowed-tools` removes tools in Claude Code while the skill is active; no other harness is known to honor it.

## Verification

| Layer | What runs | What it proves |
| --- | --- | --- |
| Structure and safety | `npm run validate:cilium-board` | Every command classed, plausible for its verb and targeted; read-only adapters; shared companion bundled with every agent and install role that uses a Cilium skill; every Cilium specialist routed by the Kubernetes maestro; canonical contract headings; fresh adapters |
| Provenance | `npm run validate:skill-references` | Every upstream claim cites a ledger row on an allow-listed official host |
| Routing | `tests/fixtures/kubernetes-maestro-routing/`, graded by `npm run validate:maestro-routing` | A keyword router's routes and live-guard gating, including adversarial phrasings; not proof that a model follows the routing table |
| Behavior | `tests/fixtures/cilium-board-evals/` | Adversarial scenarios run by a model and graded by another; weak evidence, see the review record |

A green gate proves the files are consistent, not that a deployment is safe. Nothing here has been tested against a live cluster.

## Install

```bash
# The whole board
npx vfa-export-agents --platform claude-code --provider cilium --repo .

# All Kubernetes network agents, including the maestro and the live guards
npx vfa-export-agents --platform claude-code --role kubernetes-network-engineer --repo .
```
