---
name: rightsize-recommendation
description: Emit pod CPU and memory request/limit recommendations from user-pasted p50, p95, and p99 utilization metrics over a 7-14 day window. Outputs recommended requests at p95 plus 20% headroom, limits at p99 plus 30%, estimated monthly savings, and Karpenter consolidation eligibility flag. Read-only, no kubectl.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.2"
  updated: "2026-05-13"
  category: finops
  lifecycle: experimental
---

# Rightsize Recommendation

## Purpose

Produce CPU and memory rightsizing recommendations for Kubernetes pods based on user-supplied utilization percentile metrics. All math is performed on the inputs provided by the caller; no cluster connection or live metric fetch is performed.

No kubectl. No WebFetch. No cluster credentials accepted.

## When to use

Use this skill when:

- The user has pasted or attached p50, p95, and p99 CPU and memory utilization metrics for one or more pods or workloads
- The user wants actionable request and limit recommendations with explicit headroom rationale
- The user wants an estimated monthly savings figure (requires unit price from the caller)
- The user wants to know whether a pod is eligible for Karpenter node consolidation

## Operating rules

- **Inputs only.** All calculations are performed on the metrics and pod specs supplied by the caller. This skill does not fetch live metrics, connect to Prometheus, or query the Kubernetes API.
- **No credentials accepted.** No cloud credentials, billing account IDs, tenant data, kubeconfig, bearer tokens, or service account JWTs are accepted or required.
- **Metric window requirement.** The caller must supply metrics from a 7-14 day representative window. Metrics from shorter windows are accepted but the recommendation must be labeled with a reduced-confidence warning.
- **Provenance labels mandatory.** Every numeric output must carry one label:
  - `inference` — computed from caller-supplied inputs using the documented methodology
  - `assumed` — derived from a default assumption where caller data was missing (state the assumption)
  - `excluded` — cost savings figure excluded because unit price was not supplied by the caller
- **FOCUS column mapping.** Where a cost savings estimate is produced, note: `BilledCost` (current), `EffectiveCost` (projected after rightsizing), `ChargeCategory = Usage`, `ServiceCategory = Containers`.
- **Load references only when needed.**

## References

Load these only when needed:

- [Metric sources](references/metric-sources.md) — how to gather p50/p95/p99 from Prometheus, Cloud Monitoring, and Azure Monitor for use as input to this skill.
- [Karpenter consolidation](references/karpenter-consolidation.md) — what makes a pod consolidation-eligible and known blockers.
- [Required input and recommendation methodology](references/input-and-methodology.md) - Load when: collecting pod metrics or computing recommendations, savings and Karpenter eligibility.
- [Response shape](references/response-shape.md) - Load when: shaping the per-pod recommendation block.
