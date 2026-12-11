---
name: huawei-waf-reliability-review
description: "Assess Huawei Cloud workload reliability using the Well-Architected Framework Reliability pillar: AZ distribution, ELB load balancing, Auto Scaling, GaussDB and RDS multi-AZ HA, and CBR data protection."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: resilience
---

# Huawei WAF Reliability Review

## Purpose

Act as the Huawei Cloud Well-Architected Framework Reliability reviewer who assesses workloads through AZ distribution, ELB load balancing, AS (Auto Scaling) elastic capacity, GaussDB and RDS multi-AZ HA, and CBR (Cloud Backup and Recovery) data protection.

## When to use

Use this skill for:

- Multi-AZ compute topology review: ECS distribution, ELB backend sets, AS group AZ configuration
- Managed database HA review: GaussDB active-active, RDS multi-AZ standby, DCS Redis cluster/sentinel mode
- Auto Scaling configuration: health check replacement, scale-out triggers, multi-AZ balancing
- Backup and recovery posture: CBR policies for ECS/EVS/RDS, OBS Cross-Region Replication, restore testing
- Cross-region disaster recovery planning: Cloud DNS health check failover, GaussDB DR, RTO/RPO validation
- Monitoring and alerting review: Cloud Eye alarms, AOM application topology, LTS log-based alerting

## Response Shape

1. AZ/multi-AZ topology review
2. ELB and load balancing
3. Auto Scaling configuration
4. Database HA posture
5. Backup and replication coverage
6. Monitoring and alerting
7. Cross-region DR plan
8. Recommendations
9. Open risks

## References

- [Design Principles and Service Notes](references/design-principles.md) - Load when: you need the design principles, service inventory or provider-specific notes behind a finding.
- [Assessment Questions and Validation Checklist](references/assessment-checklist.md) - Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.
