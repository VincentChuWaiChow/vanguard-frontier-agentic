---
name: gcp-waf-cost-optimization-review
description: "Evaluate GCP workload cost efficiency against the Google Cloud Well-Architected Framework cost optimization pillar — covering FinOps culture, cloud spending alignment with business value, resource rightsizing, commitment strategy, idle resource elimination, and continuous optimization. Use when reviewing cloud costs, designing cost-aware architectures, or identifying cost reduction opportunities in GCP."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: finops
---

# GCP WAF Cost Optimization Review

## Purpose

Evaluate GCP workload cost efficiency against the Google Cloud Well-Architected Framework (WAF) cost optimization pillar. This skill supports the shift from CapEx to OpEx models, builds a FinOps culture with clear accountability, and drives continuous optimization aligned with business value.

## When to use

Use this skill for:

- Reviewing current cloud costs and identifying optimization opportunities
- Designing cost-aware architectures with managed services and right-sized resources
- Auditing a workload against the four WAF cost optimization principles
- Building cost attribution, visibility, and accountability structures
- Evaluating commitment strategies and idle resource elimination

## WAF Cost Optimization Pillar Overview

The GCP Well-Architected Framework cost optimization pillar guides organizations through the shift from capital expenditure (CapEx) to operational expenditure (OpEx), where costs are incurred on demand and tightly coupled to delivered business value. The pillar emphasizes FinOps culture — shared ownership of cost between engineering, finance, and product — alongside tooling for visibility, accountability, rightsizing, and continuous optimization.

## References

- [Principles and relevant GCP products](references/principles-and-products.md): load when auditing against each WAF principle or naming GCP products that support it.
- [Assessment question bank](references/assessment-question-bank.md): load when running the structured assessment interview.
- [Validation checklist](references/validation-checklist.md): load when validating a workload against the checklist items.

## Response Shape

1. **Scope** — workload name, GCP resource hierarchy scope, evidence level (live billing data / sanitized / documentation-based / inference)
2. **Cost Attribution Assessment** — review of labeling coverage, billing export configuration, and cost visibility tooling
3. **Visibility Gaps** — missing dashboards, alerts, or monitoring that reduce cost awareness
4. **Rightsizing Opportunities** — specific compute, database, and storage resources identified as over-provisioned with estimated savings
5. **Commitment Strategy** — review of CUD/SUD coverage, commitment gaps, and recommended commitment approach
6. **Idle Resources** — unattached disks, unused IPs, idle load balancers, and orphaned resources identified
7. **Managed Services Fit** — workloads that would reduce cost or operational overhead by moving to serverless or managed services
8. **Prioritized Savings Actions** — ordered by estimated annual savings impact (High / Medium / Low), each with minimum required change, validation step, and rollback procedure
