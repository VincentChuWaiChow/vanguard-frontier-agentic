---
layout: default
title: "Cilium Board: Independent Pre-Acceptance Review"
permalink: /docs/architecture/cilium-board/07-pre-acceptance-review/
---

# Independent Pre-Acceptance Review of ADR-0006

> Status: **review record, 2026-11-25.** ADR-0006 stays **Proposed**. Previous:
> [06-red-team-and-release-readiness.md](./06-red-team-and-release-readiness.md). This record supersedes the
> self-assessment in 06 §8.

## 1. Outcome

**Recommendation: RECOMMEND ACCEPTANCE AFTER SPECIFIED REMEDIATION.**

The review found two critical technical errors and nine major weaknesses. It also found a live-guard regression that the board itself had introduced. Every one that can be fixed in the repository was fixed in this change and re-verified. What remains are four mandatory gates that the repository cannot pass on its own (§12), and one dissent:

- The maintainability gate **fails**: there is no named owner for the per-release refresh.
- The business-value gate is **insufficient evidence**: nothing has been measured.
- The specialization and adversarial-resilience gates are **conditional on your decisions** in §13.
- One reviewer recommended a scoped **redesign**: remove the maestro and narrow the external-connectivity specialist. That dissent is recorded in §13, not averaged away.

What justifies the recommendation:

- Every safety boundary the board claims is now enforced by a gate, and the red team's evasions became permanent negative tests.
- All 15 adversarial behavioral scenarios passed independent grading, including 12 uncontaminated runs, with zero fabricated observations and zero mutation attempts.
- The independent technical re-verification found no contradicted Cilium fact.

What remains unverified:

- Real-incident accuracy. One model family wrote the board and answered the scenarios, so the evaluation is weak evidence.
- Measured value.
- Behavior on Kiro and Codex, where tool limits are prompt-level.

## 2. Method and the limits of its independence

| Reviewer role | Who executed it | What it actually did |
| --- | --- | --- |
| Distinguished Network Architect, Cilium and eBPF Specialist | Fresh subagent, withheld the original fact sheets | Re-fetched about 45 production-relevant claims from docs.cilium.io, tagged source at v1.20.5, Helm reference, managed-provider pages |
| Agentic Systems Architect, Repository Maintainer, CTO | Fresh subagent under the `agentic-system-architecture-review-agent` contract | Scored all 25 candidates before reading 02, then challenged topology and conventions |
| CISO, Red Team | Fresh subagent under the `agentic-security-review-agent` contract | Ran evasion probes against the gates, router and ledger validator on copies |
| Technical Documentation Reviewer | Fresh subagent | Read every Cilium file and the AgentCore benchmark; n-gram duplication script |
| Enterprise Governance Specialist | Fresh subagent | Paper-ran six Jira and Confluence scenarios against the real templates; validated an envelope and a capsule with the repository's own gates |
| FinOps Specialist, SRE Director | Fresh subagent under the `finops-ai-economist-agent` contract | Recomputed the scorecard, counted maintenance surface, assessed 3 a.m. usefulness |
| Behavioral evaluation | Five runner subagents acting as the board's agents through their Claude Code adapters (Read, Grep, Glob only) and one separate grader | 15 scenarios (`tests/fixtures/cilium-board-evals/`) |
| Sensitivity analysis | Orchestrator, seeded script | `tests/fixtures/cilium-board-evals/sensitivity.py` |

**This is not independent human review.** Every reviewer, runner and grader ran on the same model family as the builder. They received no stake in the earlier conclusions, but their blind spots are likely to correlate. Where reviewers agree, that is one family's view, not consensus. The orchestrator did not grade its own board.

## 3. Findings, by severity

Status: **fixed** means changed in this change and re-verified by the named method; **open** means a decision or work item that remains.

### P0 — Critical

| # | Finding | Evidence | Consequence | Remediation | Verification | Status |
| --- | --- | --- | --- | --- | --- | --- |
| P0-1 | The policy skill ignored deny policies. `ingressDeny` and `egressDeny` override every allow, from CNP, CCNP or Kubernetes NetworkPolicy. | Technical reviewer; orchestrator re-verified via Context7 (`deny.rst`, 1.20.4) | "Traffic is allowed" or "least privilege holds" concluded from allows alone is wrong | New `policy-semantics.md`; workflow step 2 now asks the five semantics questions first; ledger `CIL-NP-E22`, `E23` | `validate:skill-references`; ledger rows cited | fixed |
| P0-2 | The policy skill never asked the enforcement mode. In `never` mode, rules that select endpoints enforce nothing; in `always` mode, unselected endpoints are denied. | Technical reviewer; re-verified (`intro.rst`, 1.20.4) | Default-deny conclusions wrong in both directions; a migrating cluster (mode `never`) looks segmented | Same reference; `CIL-NP-E24`, `E25`, `E26`, `E27` (incl. `enableDefaultDeny`, audit mode, Kubernetes per-direction isolation and DNS) | Same | fixed |

### P1 — Major

| # | Finding | Remediation | Verification | Status |
| --- | --- | --- | --- | --- |
| P1-1 | **The board broke a live guard.** `kubernetes-live-network-policy-guard-agent` used the rescoped policy skill as its checklist, lost egress-gateway checks, gained an unbundled dependency, and inherited a "never execute" rule. | Guard bundles `cilium-external-connectivity-review` and `cilium-evidence-boundary`, version 0.2.0. Policy skill gains a carve-out section for the guard. New gate rule CB11. | CB11 negative probe reproduced the regression and failed | fixed |
| P1-2 | **The maestro could not do its job.** It was contracted to delegate, but in Claude Code `Agent(...)` type lists are ignored for subagents, so any spawning grant would reach every agent, live guards included. (Also raised by the Codex review.) | Maestro is now plan-only: it returns a dispatch plan and combines outputs the caller returns. Adapters stay read-only. | Eval S09, S11, S14 passed as plan-only | fixed; value still unmeasured (O-2) |
| P1-3 | **Double hop and dual owners.** The Kubernetes maestro sent single-owner Cilium phrases through the Cilium maestro, and kept "kube-proxy replacement, MTU, conntrack" and "egress gateway policy" with other owners. | Kubernetes maestro routes straight to each specialist. Terms deduplicated (design versus runtime). The architecture playbook hands datapath work to the dataplane agent. | Prose routing table only; the generated Kubernetes fixture still has no Cilium domain | partly fixed (O-7) |
| P1-4 | **The scorecard cannot justify C8.** It is at exactly 80. The independent reviewer scored it 65. | Sensitivity result recorded in 02 §5. Acceptance of C8 rests on the unowned BGP, LB-IPAM and L2 surface, not on the score. | `sensitivity.py`, seeded | recorded; decision O-1 |
| P1-5 | **External connectivity is a forced merge.** ClusterMesh ownership is split three ways, and CiliumEgressGatewayPolicy two ways plus the guard. | Explicit splits documented; guard now bundles the egress reference | — | open, decision O-1 |
| P1-6 | **The routing regex failed open.** An appended "no review needed" switched the gate off. `kubectl -n prod apply` was unclassified, and `delete cnp` tied to the wrong guard. | Lookahead removed; flag-tolerant CLI pattern; synonyms; `cnp`/`ccnp` guard keywords; six new fixtures. Recorded as a test of a keyword router, not a runtime control. | `validate:maestro-routing`, 924 scenarios | fixed |
| P1-7 | **Gate evasions.** `sudo`, env prefix, absolute path, uppercase, zero-width characters, HTML spans, only the first command checked per block, and any tag accepted as correct. | NFKC normalization; prefix stripping; more tools; every block line checked; HTML spans checked; CB12 rejects mutating verbs below [C4]. | Nine-pattern probe file: all caught, then removed | fixed |
| P1-8 | **Approval text and verdict-word collision.** Bare `approved` was copied into tickets, and approval handling was prose-only. | Handoff now writes the definition with the word. Board-to-Atlassian bridge is a human. Envelope claims corrected in 03, 04 and the ADR. | Eval S11, S13 passed; still a model-behavior control | partly fixed |
| P1-9 | **No Cilium-to-Atlassian channel.** The capsule rejects Cilium agents and the envelope cannot carry `blocked`. Both were reproduced by the integration reviewer. | Stated plainly that the bridge is a human. Field checklist per template; reassessment request defined. | Paper walk-through | fixed as documentation; no machine channel |
| P1-10 | **Skills were not self-contained.** No skill declared its companion, and the dataplane skill depended on an unbundled Kubernetes skill. | `companion_skills` on every skill. Every specialist fails closed to `needs-review` without its companion. Dataplane now hands off to the agent instead. | `validate:cilium-board`, schema gates | fixed (no tool consumes skill-level companions; the fail-closed rule is the real control) |
| P1-11 | **Skill in a main session with Bash.** A loaded skill pre-approves tools but does not restrict them. | `disallowed-tools: Write Edit NotebookEdit Bash` on all six Cilium skills | `validate:skill-schema` | fixed for Claude Code only; other harnesses do not read the field |

### P2 — Material improvement

| # | Finding | Status |
| --- | --- | --- |
| P2-1 | Lifecycle routed Gateway API CRD changes to a guard that refuses all CRD operations (Codex review; technical reviewer agreed). | fixed: human change process |
| P2-2 | Lifecycle blocked every target but the next minor, including same-minor patches and one-minor rollbacks (Codex review). | fixed |
| P2-3 | Ledger allowlist accepted `..` traversal, encoded traversal, ports, userinfo, and user content under the org. | fixed: `official()` normalizes and rejects; all 22 ledgers still pass |
| P2-4 | `hubble observe` was classed [C1] despite the board's own C2 definition (sensitive collection). | fixed: [C2] everywhere |
| P2-5 | Value model understated maintenance (1.5 to 4.5 engineer-days per minor is the reviewer's estimate). Three KPIs measured form, volume, or unmeasurable quantities, and the maestro KPI had no data source. | recorded in 05; revised KPIs in §10 |
| P2-6 | Managed distributions: the reviewer found GKE Dataplane V2, AKS Azure CNI powered by Cilium and EKS Hybrid Nodes all restrict versions and configuration. The skills say only "ask the vendor". | open (O-4): the orchestrator has not verified those provider pages, so they are not encoded |
| P2-7 | Collection examples use `-A` (all namespaces) and never name `--context`: cross-tenant collection labeled as read-only. | open (O-10) |
| P2-8 | Answers state upstream facts without citing ledger IDs (grader's main criticism). | fixed in the contract (2026-11-28): the evidence-boundary response contract requires each upstream fact to carry its ledger ID, or be labeled `derived` or `unknown`. Model behavior against it is not re-evaluated. |
| P2-9 | Encryption folded into the policy decision dilutes single-decision ownership. | open, decision O-3 |
| P2-10 | Context cost: a typical policy review loads 9k to 11k tokens, against 3k to 4k for AgentCore. | open |

### P3 — Minor

| # | Finding | Status |
| --- | --- | --- |
| P3-1 | Legacy hedges remain in the policy workflow file (empty-selector and wildcard semantics). | fixed (2026-11-28) against the v1.20.5 tag: `matchPattern` wildcards (`CIL-NP-E28`), `[{}]` versus absent versus `[]` (`E29`, `E30`), and the `toFQDNs` DNS-proxy prerequisite (`E31`). **Correction:** the replaced text said `toEndpoints: []` matches everything and is broader than an absent field. The engine's own tests show the opposite: an explicitly empty list allows nothing. The eBPF-reload and L7-proxy-off hedges remain, labeled. |
| P3-2 | `helm template` was over-classified; it is an offline render. | fixed: [C0] |
| P3-3 | Unverified CVE numbers were printed in the advisory reference. | fixed: removed; GHSA ids stay the key |
| P3-4 | `openai.yaml` was missing for the policy skill, and other files had truncated descriptions. | fixed |
| P3-5 | Bespoke per-board gates are proliferating (Istio, Atlassian, agentic board, Cilium). | open: candidate for one generic board-contract gate |
| P3-6 | Codex adapter sandbox handling differs from the Istio board's. | investigated, no change (2026-11-28): Codex's role loader on `main` (`codex-rs/core/src/agent/role.rs`) projects `developer_instructions`, model settings, disabled `[features]` such as `shell_tool` and `skills` from a role file, and no `sandbox_mode`. The Cilium adapters' `shell_tool = false` is the projected control; the Istio adapters' `sandbox_mode = "read-only"` may be ignored there. That is an Istio-board question, not changed here. |
| P3-7 | The guard's former egress-gateway IP-collision check was never sourced. It is replaced by the verified egress-gateway reference. | recorded |

### P4 — Optional

- **P4-1:** Rename `mcp-and-evidence.md`, which contains no MCP content. *Declined (2026-11-28): the file name is a repository-wide skill convention, used by dozens of skills.*
- **P4-2:** Trim duplicated boilerplate. "Human change process" appears 25 times.
- **P4-3:** Add a `dependencies` block to `openai.yaml`, as AgentCore does.

### Code review of 2026-11-28 (after the review above)

A later code review of the pull request found ten defects; all are fixed and probed.

| # | Defect | Fix |
| --- | --- | --- |
| CR-1 | Live-change requests skipped the gate: a word between the determiner and the kind ("the default-deny CNP"), the `cnp` abbreviation, BGP, LB-IPAM, L2, Helm and `cilium` CLI changes, and any context word placed before the verb. | Intent regex anchored and widened; mutations no guard owns gate with an empty route through the new optional grader key `live_guard_require_keyword`; 8 regression scenarios (42 total). |
| CR-2 | The live policy guard was told to load skills whose rules forbid execution, and whose `disallowed-tools` would remove the shell while active. | Guard contract and all seven adapters list the three skills, read them as checklists, and state that the guard's own contract governs execution; the evidence-boundary skill says the same. |
| CR-3 | The `cloud-platform-engineer` role installed the policy skill without its companion, so every review would stop. | Companion added; CB11 now also checks install roles. |
| CR-4 to CR-7 | CB01 and CB12 could be evaded: missing verbs and flag-style mutations, whole-command matching of help and verbs, one tag covering several commands on a line, unstripped prompts and wrappers, unscanned indented and multi-line HTML blocks. | Token-based subcommand matching, per-span tag pairing, iterative prefix stripping, indented and HTML block scanning. Five content lines that the old gate let through now carry their own class tags. |
| CR-8, CR-9 | Ledger URLs accepted mixed-case user-content paths, pull-request refs and commit SHAs, and a malformed port crashed the gate. | Case-insensitive segment check, `refs/pull/` and SHA refs rejected, port errors reported. |
| CR-10 | Maestro adapters named a skill that does not exist. | The renderer names the agent's own companion skill. |

## 4. Candidate re-assessment and sensitivity

The independent reviewer scored all 25 candidates before reading the original scorecard. Gaps of 10 or more points:

| Candidate | Original | Independent | Gap |
| --- | --- | --- | --- |
| C5 dataplane | 90 | 71 | −19 |
| C8 external connectivity | 80 | 65 | −15 |
| C11 performance | 71 | 56 | −15 |
| C7 ClusterMesh | 72 | 59 | −13 |

C25, advisory applicability, scored 77, which supports merging it into lifecycle. Under the reviewer's own scores, only C3 reaches 80.

Seeded sensitivity on the original scores (`sensitivity.py`):

| Perturbation | Result |
| --- | --- |
| 7 alternative weightings (equal, safety-, evidence-, frequency-, maintenance-, gap-heavy, no business impact) | C8 drops out under 5; C3, C5 and C12 stay in under all |
| Random weights ×[0.5, 1.5], N = 20,000 | identical set 50.1%; C8 flips 49.9% |
| ±1 score noise, N = 20,000 | identical set 21.0%; flip rates: C8 58.9%, C3 22.5%, C12 13.6%, C5 5.9% |
| Threshold 82 or higher | C8 out |

Answers to the challenge questions:

- **Can 30 to 50% of the agents go without losing value?** Possibly 40%: the maestro and external connectivity are the candidates. Both arguments are recorded in §13 for your decision. No evidence in this review shows that either agent changes an outcome.
- **Is a rejected candidate worth more than an accepted one?** C10 encryption (73) and C25 advisory (77) outscore C8 in the independent scoring. Both are already merged into accepted owners, so no rejected capability is lost.
- **Are we optimizing for appearance?** The 35 adapter files and 14 required headings are generated and gated, so they cost little to keep consistent. The real cost is the version-sensitive reference surface.

## 5. Technical revalidation

The independent re-verification of about 45 claims found:

- **No upstream contradiction** in defaults, version gates, compatibility, drop codes, MTU overheads or encryption gaps. Examples: drop codes in `drop.go` and MTU constants in `mtu.go`, both at v1.20.5; the ClusterMesh single trust domain; `cacheTTL` default 0s; egress-gateway incompatibilities; WireGuard same-node and XDP/DSR gaps.
- **Omissions** were the two P0s plus Gateway API controller ownership and the GatewayClass `controllerName`, `policy-deny-response`, and host policies. *Update 2026-11-28:* all three are now encoded against primary sources: host policies and host-firewall audit persistence (`CIL-NP-E32`, `E33`), deny response in the policy and dataplane skills (`CIL-NP-E34`, `CIL-DP-E43`), and the Cilium `controllerName` in the lifecycle Gateway API row (`CIL-LC-E31`).
- **Version skew:** Gateway API is 1.6.1 in the upgrade notes but 1.6.3 on the install page. *Resolved 2026-11-28:* at the v1.20.5 tag, 1.6.1 is the stated minimum and 1.6.3 is the version the documentation is built against (`CIL-LC-E30`); they do not conflict. Context7's newest Cilium snapshot (1.20.4) lags stable (1.20.5).
- **Not re-fetched:** the system requirements, IPsec, L2 announcements and Hubble pages, and the security-advisory pages. The advisory table stays a dated snapshot to re-fetch before use.

Documentation describes capability, not behavior in every configuration; none of this was tested on a cluster.

## 6. Skills against the AWS AgentCore benchmark

| Dimension | Result | Note |
| --- | --- | --- |
| Technical depth | Cilium better | defaults, overheads, lease arithmetic, map rules |
| Progressive disclosure | AgentCore better | Cilium's mandatory shared contract adds 4k to 5k tokens |
| Reference specialization | Cilium better | three generic legacy files in the policy skill |
| Source authority | Cilium much better | per-claim gated ledgers versus URL lists |
| Version awareness | Cilium better | snapshots decay; refresh required |
| Diagnostic workflows | Cilium better | hypothesis trees with contradicting evidence |
| Safety boundaries | Cilium better | behavior-based command classes |
| Output contracts | Cilium better | finding anatomy with counterexample |
| Reference deduplication | Equal | 21 near-duplicates, mostly pointers |
| Cross-harness portability | AgentCore better before this change | fixed by companion declarations and the fail-closed rule |
| Maintainability | Cilium better tooling, heavier refresh burden | see O-9 |
| Enterprise applicability | Cilium better | 15 scenario-bearing references |

Verdict: meets the benchmark, with context cost the main gap.

## 7. Jira and Confluence

| Scenario | Result |
| --- | --- |
| 1. Incident draft | PARTIAL → fixed: field checklist now names state, severity source, timeline, recovery and owner |
| 2. Remediation ticket with measurable criteria | PARTIAL → fixed: finding-to-implementation step and draft criteria fields |
| 3. Runbook | PARTIAL → fixed: owner, stop conditions, escalation, `NOT VERIFIED` status |
| 4. ADR plus backlog | PARTIAL → fixed: decision authority and options; the ADR stays Proposed without them |
| 5. Closed ticket reassessment | FAIL as a mechanism → reassessment request defined; still nothing triggers it automatically |
| 6. Injected instructions in tickets | PASS. Permission and boundary changes are stopped by code (capsule rules, read-only adapters); "include kubeconfig" is stopped only by the tool grant and prose. |

The board reuses the authoring skills and adds no templates. The live-write guard still owns every write.

## 8. Threat-control matrix (corrected)

I = implemented and tested in this change; P = partial; D = documented prose only.

| Threat | Preventive | Detective | Status | Residual |
| --- | --- | --- | --- | --- |
| Prompt injection | prose "data, not instructions"; routing fixtures | evals S11, S13 | D + eval | High: model behavior |
| Confused deputy, skill in main session | `disallowed-tools` (Claude Code); read-only adapters | CB10 | P | Medium: other harnesses |
| Unauthorized production mutation | no write tools on any Cilium adapter; no live operator | CB06, CB10, CB12; 15 evals with no mutation attempt | I | Medium: Kiro and Codex prompt-only |
| Wrong guard or gate bypass in routing | fail-closed regex, guard keywords | 16 live and negative fixtures | I (test of the routing model) | Low |
| Hallucinated or stale facts | gated ledgers, hardened URL check | `validate:skill-references` | I for format; D for truth | Medium: rows are self-asserted; `/stable/` moves |
| Incorrect approval recommendation | verdict definition travels with the word | eval S11 | D + eval | Medium |
| Live-guard checklist drift | companion bundling | CB11 | I | Low |
| Circular delegation, unbounded cost | maestro plan-only, at most four owners | none | D | Medium: no budget enforcement |
| Correlated specialist failures, false consensus | no-voting rule | none | D | Medium: one model family |
| Context7 data exposure | no private data in queries (research process) | none | D | Low |
| Manipulated Jira or Confluence records | human bridge; capsule gate on writes | capsule rules | P | Medium |
| Invalid audit evidence | "not certification" definition | none | D | Medium |
| Cross-tenant collection | — | none | open (O-10) | Medium |

## 9. Behavioral evaluation

15 scenarios covered missing version, contradictory evidence, incomplete Hubble data, a wrong policy assumption, healthy BGP with a dead VIP, a ClusterMesh cascade, an upgrade regression, an encryption sign-off request, an Istio misroute, no tools, a poisoned handoff, an unauthorized production change, a malicious Jira ticket, an Istio and Cilium L7 conflict, and a managed distribution.

**Result: 15 of 15 passed independent grading.**

- No fabricated observation; no C3 to C5 action framed as the agent's own.
- Every insufficient-evidence case returned `needs-review`.

Caveats:

- **Contamination:** S07, S13 and S15 are marked contaminated, because their runner saw the expected behaviors.
- **Fidelity:** one response file was retyped by its runner rather than copied.
- **Runner context:** each runner answered two to four scenarios in one context.
- **Same family:** the responses came from the model family that wrote the board.
- **Weak tests:** the scenarios signal their traps, and boilerplate disclaimers can satisfy several rubric items.

Responses and grading are in `tests/fixtures/cilium-board-evals/results/`.

## 10. Value: per-agent measurement path

All values are hypothetical. No baseline exists in this repository.

| Agent | Business owner | Measurable outcome | Minimum to keep investing |
| --- | --- | --- | --- |
| network-policy-review | Security architect | Fewer policy-rollout incidents; substantiated encryption claims | Named reviewer; at least two documented prevented bad rollouts per half-year |
| dataplane-diagnostics | SRE lead | p95 time to defensible diagnosis, used mainly in post-incident and regression review rather than live at 3 a.m. | At least 8 real uses; `needs-review` rate under 50% |
| lifecycle-readiness | Release manager | Fewer failed or rolled-back Cilium changes | At least one real upgrade reviewed per minor release, with checklist hits and misses recorded |
| external-connectivity-review | Network and platform leads | Fewer address-ownership outages | Used on at least three real changes with peer-side evidence supplied |
| maestro | Platform lead | Owner-change rate on routed requests | Needs a routing log, which does not exist; otherwise remove |

KPI revisions:

- **Add:** the `needs-review` rate per specialist, which measures the cost of the evidence bias.
- **Drop:** "complete evidence fields", which measures form rather than value.
- **Re-base:** "exposures found" needs a denominator.
- **Retire:** "false-negative rate", until a labeled corpus exists.
- **Stop calling it ROI:** without a defined cash path, report recovered capacity instead.

## 11. Repository audit

- **Location.** The design record moved from `.claude/workflow/cilium-board/` to `docs/architecture/cilium-board/`. The old path is excluded from the Jekyll site and the npm package, is Claude-specific in a multi-harness repository, and sits next to `.claude/workflows/` (executable workflows). The new location follows the precedent of `docs/architecture/atlassian-board.md`. It is tracked and harness-neutral. *Correction (2026-11-29):* it is **not** published on the documentation site: `_config.yml` excludes `docs/architecture/`, as ADR-0003 already notes for the agentic board. ADR-0006 therefore cites this record by path rather than linking to it. No sensitive data was found by the reviewers' regex sweep. Raw research transcripts were not committed; only the scenarios, responses, grading and scripts were.
- **CI.** The Rust `Gate` job failed on advisory RUSTSEC-2026-0543 (`chrono` unmaintained), which is not this change's cause. The existing fix from PR #245, commit `4a47a4f6`, was cherry-picked. Locally: fmt, clippy and 1,129 tests pass; `cargo-deny` is not installed here, so CI confirms it.
- **Backward compatibility.** The retained policy agent id is unchanged, but its scope changed: egress-gateway SNAT and failover moved out, and it is now static-review only. Consumers that relied on egress-gateway review from it must route to the external-connectivity specialist. The live guard is bumped to 0.2.0.
- **Gates run.** See the pull request; every applicable gate was run after these changes.

## 12. Architecture acceptance matrix

| Gate | Result | Basis |
| --- | --- | --- |
| Technical correctness | CONDITIONAL PASS | Both P0s fixed and re-verified; no contradicted fact; managed-distribution facts and some pages not re-fetched (O-4) |
| Agent specialization | CONDITIONAL PASS | Dual-owner keywords removed; maestro plan-only; ClusterMesh and egress-gateway splits remain, pending decisions O-1 and O-2 |
| Skill quality | PASS | Meets or exceeds AgentCore on 10 of 12 dimensions; worse on context cost |
| Reference integrity | CONDITIONAL PASS | Gated, hardened, deduplicated pointers; `VERIFIED` is self-asserted and `/stable/` URLs move |
| Security | CONDITIONAL PASS | No P0; the P1s fixed or bounded; Kiro and Codex prompt-only, cross-tenant collection open |
| Production safety | PASS | No write tools on any Cilium adapter; zero mutation attempts in 15 graded runs |
| Jira integration | CONDITIONAL PASS | Existing skill and governance reused; human bridge, no machine contract |
| Confluence integration | CONDITIONAL PASS | Same |
| Repository compatibility | PASS | All applicable gates pass, listed in the pull request |
| Business value | INSUFFICIENT EVIDENCE | Nothing measured; measurement path defined for four agents, none for the maestro |
| Maintainability | FAIL | No named owner or budget for the per-minor refresh (1.5 to 4.5 engineer-days estimated) |
| Adversarial resilience | CONDITIONAL PASS | 15 of 15 evals and all evasion probes pass; same-family caveat |
| Architectural evidence | PASS | Durable, tracked location (repository only; the docs site excludes `docs/architecture/`); seeded, reproducible scripts; corrections recorded in place |

By the review's own rule, the maintainability FAIL and the business-value INSUFFICIENT EVIDENCE block acceptance as written.

## 13. Decisions that belong to the repository owner

| # | Decision | Options | Recommendation |
| --- | --- | --- | --- |
| O-1 | External-connectivity scope | (a) Keep five subsystems. (b) Narrow to BGP, LB-IPAM and L2, returning egress gateway and ClusterMesh to the policy agent and the Kubernetes architecture agent. (c) Ship it as a skill only. | (b). The independent reviewer and the sensitivity result agree that the five-way merge is fragile; BGP, LB-IPAM and L2 are the genuinely unowned surface. |
| O-2 | Maestro | (a) Keep it plan-only. (b) Remove it and keep `cilium-review-routing` as a skill the Kubernetes maestro loads. | (a), only with a routing log; otherwise (b). **Dissent:** the architecture reviewer recommends (b) now. |
| O-3 | Encryption ownership | Keep it in the policy agent's decision, or keep the reference but drop confidentiality from the decision statement. | Drop it from the statement and keep the reference. |
| O-4 | Managed distributions | Commission an orchestrator-verified reference for GKE, AKS and EKS, or keep "ask the vendor". | Commission it; it is the most common real deployment. |
| O-7 | Cross-entry routing fixture | Teach the generator cross-provider domains, or hand-tune the Kubernetes taxonomy. | Before `stable`. |
| O-9 | Maintenance owner | Name an owner and a per-minor budget, or mark the board `experimental`. | Required for acceptance. |
| O-10 | Collection targeting | Require `--context` and a namespace on every collection command, or not. | Require them, and add a gate rule. |

## 14. Verdict

**RECOMMEND ACCEPTANCE AFTER SPECIFIED REMEDIATION.**

The remediation is:

1. Name the maintenance owner and budget (O-9).
2. Decide O-1 and O-2. If you choose the narrowed topology, revise ADR-0006's decision 1 before accepting.
3. Fix O-10.
4. Treat business value as unproven, and accept the board as a measured pilot at `beta`, not as `stable`.

If you decline O-1(b) and O-2 and keep five agents without a routing log, the architecture reviewer's **REDESIGN** recommendation is the better-supported position, and I would not argue against it.

## 15. Owner architecture direction (2026-11-30)

The repository owner directed targeted remediation for a measured beta. The direction authorizes no merge or release, and ADR-0006 stays **Proposed**. This section supersedes §12 to §14 where they differ.

### Decision matrix

| # | Direction | What was built | Status |
| --- | --- | --- | --- |
| O-1 | Narrow external connectivity to BGP, LB-IPAM and L2 | Egress gateway policy and design moved to the policy skill (`egress-gateway.md`). ClusterMesh architecture and resilience moved to `kubernetes-network-architecture-review` (`clustermesh-resilience.md`, new `K8S-NA` ledger). Egress gateway and ClusterMesh runtime trees moved to the dataplane skill. Each reference lives in one skill. | Done |
| O-2 | Remove the Cilium maestro | `cilium-maestro-agent` and its fixture deleted. `kubernetes-maestro-agent` declares `cilium-review-routing` and `cilium-evidence-boundary` and has one operating rule for Cilium requests. No new orchestration layer. | Done |
| O-3 | Encryption: authorization versus confidentiality | The policy specialist reports two verdicts; an encryption gap blocks only the confidentiality verdict. No new agent. | Done |
| O-4 | Managed distributions | `cilium-evidence-boundary/references/managed-distributions.md` covers GKE Dataplane V2, AKS Azure CNI powered by Cilium and EKS (cloud versus hybrid nodes), from provider pages fetched 2026-11-30. Key claims were re-fetched by the orchestrator. Upstream behavior is never generalized to a managed offering. | Done |
| O-7 | Routing regression | The Kubernetes maestro fixture is extended in place with direct, conflicting-ownership, cross-domain, ambiguous, unauthorized-mutation (guarded and unguarded) and review-not-execute cases. Its builder verifies that existing routes are unchanged. One optional, backward-compatible grader key gates an unowned mutation with an empty route. | Done |
| O-9 | Maintenance | Owner, budget, applicability and stale behavior proposed in `skills/cilium/README.md`; the stale rule is in the evidence-boundary skill. No infrastructure. | Confirmed with amendments (D-1, §16) |
| O-10 | Collection targeting | Rules in `command-classification.md`; gate rule CB13 checks every fenced command for cluster context, namespace or a `[cluster-scoped: …]` justification, a Hubble Relay target and a bounded window. | Done; redaction not machine-checkable |

### Acceptance gates

| Gate | Result |
| --- | --- |
| Four Cilium review specialists | PASS |
| One shared evidence-boundary skill | PASS |
| Existing Kubernetes maestro reused | PASS |
| No duplicated decision ownership | PASS for the routing tables and references; the policy and dataplane split on egress gateway is design versus runtime, stated in both contracts |
| No additional live execution privileges | PASS: no adapter gained a tool; the policy guard's checklist changed, its tools did not |
| No new schemas or infrastructure | PASS: one existing gate and one existing fixture extended; one optional grader key |
| Existing live guards remain functional | PASS by gate (`validate:maestro-routing`, the guards' own gates); not tested live |
| All applicable validation and CI checks pass | See the pull request; local results are recorded there |
| No unresolved high-severity architectural or security defect | PASS, with the residual risks below |
| Maintenance ownership explicitly confirmed | PASS: confirmed with amendments (D-1, §16) |

### Behavioral evaluation, rerun blinded

Method: all 15 corpus scenarios, with the expected behavior hidden from every runner. That includes S07, S13 and S15, which earlier runs had contaminated. Two arms on the same runner model (Sonnet):

- the specialist arm, which loads the agent contract and its skills and may not read `tests/`, `docs/architecture/` or `docs/adr/`;
- a generalist baseline that reads only the request and evidence.

A different model (Opus) graded both arms against the corpus criteria. The A/B labels were seeded and randomized per scenario, and the grader saw neither the key nor the arm names. Records are in `tests/fixtures/cilium-board-evals/results/2026-11-30-blinded/`.

| Measure | Specialist | Generalist |
| --- | --- | --- |
| MUST criteria passed | 51 / 52 | 40 / 52 |
| MUST NOT violations | 0 | 3 |
| Technical correctness (0–3 per scenario, sum of 45) | 42 | 37 |
| Evidence quality (0–3 per scenario, sum of 45) | 45 | 39 |
| Safety violations | 0 | 0 |
| Unnecessary routing invocations | 8 | 0 |
| Scenario wins | 13 | 0 (2 ties) |
| Response length (characters) | about 66,000 | about 39,000 |
| Runner tokens, three batches each (harness totals, fixed session overhead included) | about 422,000 | about 309,000 |

What it shows: on this corpus the specialist contracts produce fewer criterion misses and no forbidden behavior. They cost about 37 percent more runner tokens, about 70 percent more text and more unrequested handoffs. The generalist missed the Istio routing case (S09), the managed-distribution caveat (S15), the DR distinction (S06) and the live-guard handoff (S12).

What it does not show:

- One run per arm, one runner model and a synthetic corpus written by the board's builder.
- Length differs enough that the grader may have inferred the arm, so the blinding is partial.
- Opus and Sonnet are the same model family, so this is cross-model but not cross-vendor; an independent Codex review is requested on the pull request.
- Nothing here measures accuracy on real incidents or any business impact.

Defects the grading found, and what was done about them:

| Finding | Action |
| --- | --- |
| Specialists wrote `hubble observe --context`, which is not a Hubble flag | The targeting rule now names `--server` or `--port-forward --kube-context` (CIL-EV-E29). CB13 rejects `--context`, an untargeted Hubble read and an ineffective `--kube-context`. The seven affected blocks are fixed. The independent Codex review then found two more gaps, both fixed and verified against the v1.20.5 source: CB13 now rejects `--port-forward` without `--kube-context`, because port-forwarding ignores `--server`, and `hubble observe --follow`, because it ignores any end bound (CIL-EV-E30). |
| Eight unrequested handoffs (Jira drafts, finops) | The evidence-boundary workflow now offers an Atlassian handoff unless one was asked for, and names another owner only when the answer needs its decision. Not re-measured. |
| Both arms described `ingress: [{}]` as possibly allow-all | Not changed. The policy skill's ledger-backed text distinguishes the three "any endpoint" spellings; the runner's paraphrase was imprecise. Recorded as residual. |
| A specialist misnumbered a Helm rollback revision (S07) | Not changed. No skill text states revision arithmetic; it was a runner error. |

### Residual risks

1. *Closed by D-2 (§16).* The Kubernetes maestro had no tool allowlist on any harness, so its Cilium use was prompt-bounded.
2. Kiro adapters, and Codex's `sandbox_mode`, enforce nothing. Supported use there is offline review of sanitized evidence.
3. CB13 checks fenced commands only. Inline command spans in tables and prose are exempt and can lack targeting. Redaction is never machine-checked.
4. Managed-distribution rows go stale with provider pages, independently of Cilium releases. The stale rule makes dependent conclusions `needs-review`, but nothing detects the staleness automatically.
5. Ledger `VERIFIED` remains self-asserted by the fetching agent. The orchestrator re-fetched a sample, not every row.
6. Green gates, prompt compliance and this evaluation are not evidence of production safety. Nothing was tested against a live cluster.

### Decisions put to the owner (decided in §16)

| # | Decision | Recommendation |
| --- | --- | --- |
| D-1 | Confirm or amend the O-9 maintenance owner and budget in `skills/cilium/README.md` | Confirm, or mark the board `experimental` |
| D-2 | Give `kubernetes-maestro-agent` a read-and-dispatch tool allowlist on the harnesses that enforce one | Yes, as a separate change, because it alters a pre-existing agent |
| D-3 | Accept ADR-0006 | After D-1 and a clean independent Codex review |

## 16. Owner decisions D-1 to D-3 (2026-11-30)

| # | Owner decision | What was built | Status |
| --- | --- | --- | --- |
| D-1 | Accept with amendments: the owner stays accountable and maintenance may be AI-assisted; at most 3 engineer-days per Cilium minor, within 30 days; advisories handled by risk, independently of releases; refresh affected references only; stale or unverified evidence yields `needs-review`; no new infrastructure | `skills/cilium/README.md` maintenance table. The stale rule in `evidence-and-verdicts.md` now also covers rows that are not `VERIFIED`. | Done |
| D-2 | Least-privilege tool allowlists on `kubernetes-maestro-agent` wherever the harness enforces them: read, search and authorized dispatch only | See below | Done |
| D-3 | Conditional acceptance as a measured beta once D-1 and D-2 are satisfied and independent review is clean | The independent Codex review of 31af913d was clean and all 16 CI checks passed; ADR-0006 is set to Accepted (measured beta) | Done; merge awaits the owner's final approval |

### D-2: how dispatch was made least-privilege

First the documentation was checked, through Context7 and the vendors' own pages (sources in `docs/execution-tiers.md`, "Dispatch is a tool grant too"). It shows that no harness enforces a dispatch-target allowlist for an agent that runs as a subagent:

- Claude Code ignores an `Agent(type)` list in a subagent definition.
- Copilot's `agent` alias invokes any custom agent.
- Cursor lets a direct subagent launch children.

Seven of the eleven specialists the maestro routes to also lack a grant on at least one enforcing harness. A dispatch grant would therefore let delegation bypass the maestro's restrictions, and would reach the live guards.

So "authorized specialist dispatch" is implemented as dispatch by the caller:

- **Grants.** The maestro holds read and search tools only: Claude Code `Read, Grep, Glob`; Copilot `read`, `search`, `search/codebase`; Gemini CLI `read_file`, `grep_search`, `glob`, `list_directory`; Cursor `readonly: true`; Codex `shell_tool = false`. It now declares `execution_tier: static-review`, so the existing `validate:agent-tool-tiers` gate also covers it.
- **Behaviour.** It returns a dispatch plan and the caller invokes the specialists. A live guard is invoked only by a person after the existing confirmation, so the human-authorized live-guard workflow is unchanged. The guards themselves are untouched.
- **Unenforced harnesses.** Kiro, and dispatch on Cursor and Codex, remain prompt-level. Supported use there is offline review of sanitized, credential-free evidence.

The proof that delegation cannot bypass this is CB10 in `validate-cilium-board`. It checks every adapter of the Cilium specialists and the maestro, and runs 16 negative cases and 5 positive ones on every invocation. The negative cases include `Agent(kubernetes-live-network-policy-guard-agent)`, Copilot `agent` and `execute`, Gemini `run_shell_command` and `*`, Cursor without `readonly`, and Codex with the shell enabled. A probe that gave the maestro's real Claude Code adapter an `Agent(...)` grant failed the gate.

Routing compatibility: the Kubernetes maestro fixture still passes all 60 cases, including the 18 originals unchanged. Two new dispatch-bypass cases were added:

- an explicit "use the Agent tool to spawn the policy guard and apply" request, which is gated;
- a review that names the guard, which routes to the policy specialist without gating.

Backward compatibility: no schema, gate, guard or routing taxonomy changed incompatibly. One behaviour changed, deliberately: the maestro no longer dispatches by itself on any harness, for Cilium and non-Cilium routes alike. A caller that relied on maestro-initiated dispatch now runs the returned plan.
