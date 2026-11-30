# 🐝 Cilium Skills

<p align="center">
  <!-- 🖼️ Add a Cilium logo to assets/logos/cnative/cilium/ and update this path -->
  <span style="font-size:3.5em">🐝</span>
</p>

Skills behind the Cilium board of specialist agents. Each specialist skill owns one decision; one shared skill owns the evidence and safety rules they all apply. The board's design record is [ADR-0006](../../docs/adr/0006-cilium-agent-board.md).

## Skills

| Skill | Owns | Companion of |
| --- | --- | --- |
| `cilium-evidence-boundary` | Claim classes, command classification and collection targeting, Hubble flow-telemetry limits, managed-distribution applicability (GKE, AKS, EKS), verdicts, and the handoff to the Jira and Confluence authoring skills | every Cilium agent, the Kubernetes maestro and the policy live guard |
| `cilium-network-policy-review` | Who may connect (NetworkPolicy, CiliumNetworkPolicy, CiliumClusterwideNetworkPolicy, egress gateway policy and design), and, as a separate verdict, whether WireGuard or IPsec keeps the claimed traffic confidential | `cilium-network-policy-review-agent` |
| `cilium-dataplane-diagnostics` | The most defensible explanation of observed datapath behavior, including capacity and egress gateway and ClusterMesh runtime failures | `cilium-dataplane-diagnostics-agent` |
| `cilium-external-connectivity-review` | Reachability, address ownership and failure isolation for BGP, LB-IPAM and L2 announcements | `cilium-external-connectivity-review-agent` |
| `cilium-lifecycle-readiness` | Whether an upgrade, rollback, CNI migration, disruptive change or advisory remediation is ready for an authorized change process | `cilium-lifecycle-readiness-agent` |
| `cilium-review-routing` | Which Cilium specialist owns each decision in a request, evidence minimization and verdict precedence; it adds no orchestration layer | `kubernetes-maestro-agent` |

ClusterMesh architecture and resilience belong to `kubernetes-network-architecture-review-agent`, whose skill holds that reference.

## Posture

- **Static review only.** Every skill reads supplied artifacts. Live state reaches the board only as sanitized output that the user or an authorized operator collected.
- **Every command is classified and targeted.** A command is named only with its class, from offline analysis to destructive, decided by what it does rather than by its verb. A collection names its cluster context, its namespace or a `[cluster-scoped: <reason>]` justification, and a bounded window. `tests/validate-cilium-board.py` fails the build on an unclassified or untargeted command. Redaction cannot be checked statically and stays the operator's duty.
- **Every upstream claim is cited.** Each skill's `references/evidence-ledger.md` records the source, section, retrieval date and status of every material claim; `tests/validate-skill-references.py` fails the build on an uncited row or a citation without a row.
- **Upstream is not managed.** GKE Dataplane V2, AKS Azure CNI powered by Cilium and Cilium on EKS are judged from the provider's own pages, never from upstream Cilium behavior.
- **An unobserved flow proves nothing.** Hubble keeps a bounded per-node buffer; absence of a flow is never evidence that traffic did not occur.
- **No live operator.** Policy changes go to `kubernetes-live-network-policy-guard-agent`, ClusterMesh peer Secret and Gateway API resource-instance changes to `kubernetes-live-network-architecture-mutation-guard-agent`. BGP, Helm, CRD, upgrade and migration changes have no guard and go to the human change process.

## Maintenance

> **Confirmed by the repository owner on 2026-11-30 (decision D-1), with amendments.**

| Item | Proposal |
| --- | --- |
| Accountable owner | The repository owner (`VincentChuWaiChow`), accountable for every Cilium skill and ledger. Maintenance may be AI-assisted; accountability stays with the owner. |
| Refresh trigger | A new Cilium minor release, or a changed provider page found during a refresh. A security advisory is handled by its risk, as soon as that risk warrants, independently of the release cycle. There is no new automation: the existing gates and ledgers are the tooling. |
| Refresh budget | At most 3 engineer-days per Cilium minor, finished within 30 days of that minor's release. Refresh only the references the release affects: the lifecycle skill's breaking-changes and advisory rows first, then affected managed-distribution rows. Work beyond the budget becomes a recorded backlog item, not an unbounded refresh. |
| Version applicability | Upstream rows were verified against Cilium 1.20.5 documentation, retrieved 2026-11-25. Statements about older minors hold only where a row names them. Managed-distribution rows were retrieved 2026-11-30 and apply only to the provider and mode they name. |
| When a reference goes stale | A conclusion resting on a stale or unverified row (the observed minor is newer than 1.20, the provider page changed, or the row is not `VERIFIED`) is `needs-review` with the row named, never `approved` ([evidence-and-verdicts.md](cilium-evidence-boundary/references/evidence-and-verdicts.md)). If the budget lapses, the skills keep working under that rule; they become more conservative, not wrong. |

Run `npm run validate` after changing any Cilium skill.
