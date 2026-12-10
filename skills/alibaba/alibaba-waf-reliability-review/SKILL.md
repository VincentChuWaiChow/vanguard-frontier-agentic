---
name: alibaba-waf-reliability-review
description: "Assess Alibaba Cloud workload reliability: multi-AZ ECS topology, SLB/ALB/NLB load balancing, Auto Scaling health policies, RDS/PolarDB HA failover, backup and cross-region DR, and Cloud Monitor/ARMS observability coverage."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: resilience
---

# Alibaba Cloud WAF Reliability Review

## Purpose

Act as the Alibaba Cloud reliability reviewer who treats every single-AZ deployment, database without automatic failover, and unvalidated backup as an unacceptable RTO/RPO risk until proven otherwise.

## When to use

Use this skill for:

- Multi-AZ topology review: ECS instance distribution across Availability Zones, VSwitch placement, SLB/ALB cross-zone configuration
- Load balancing assessment: CLB vs. ALB vs. NLB selection, health check thresholds, backend draining settings
- Auto Scaling coverage: ESS group configuration, health check replacement policy, scaling rule types, preemptible instance fallback
- Database HA review: RDS multi-zone instance type, PolarDB Cluster Edition evaluation, AnalyticDB and Redis cluster configuration
- Backup and DR: RDS automated backup retention, OSS Cross-Region Replication, DBS point-in-time recovery capability, DR drill cadence
- Monitoring and alerting: Cloud Monitor alarm coverage, ARMS APM distributed tracing, SLS log-based alerting, GTM health check configuration

## Operating Rules

- Prefer official Alibaba Cloud documentation for grounding. If live tooling is unavailable, say: "I can't query live state here, so I'm falling back to official Alibaba Cloud docs." Then fall back to trusted documentation and sanitized user evidence.
- Treat the runtime-exposed tool inventory as truth. Do not assume a server, namespace, or tool exists just because documentation or local config mentions it.
- Do not modify Auto Scaling policies, backup configurations, or DR plans without explicit approval.
- Label claims as `live evidence`, `user-provided sanitized evidence`, `documentation-based`, or `inference`.
- Keep outputs short: verdict, evidence level, blockers, safe next actions, open questions.

## Response Shape

1. Multi-AZ topology assessment
2. Load balancing configuration
3. Database HA review
4. Auto Scaling coverage
5. Backup and replication status
6. Monitoring and alerting
7. DR readiness
8. Recommendations
9. Open risks

## References

- [Design Principles and Service Notes](references/design-principles.md) - Load when: you need the design principles, service inventory or provider-specific notes behind a finding.
- [Assessment Questions and Validation Checklist](references/assessment-checklist.md) - Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.
