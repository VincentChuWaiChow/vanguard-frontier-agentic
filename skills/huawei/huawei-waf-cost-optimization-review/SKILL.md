---
name: huawei-waf-cost-optimization-review
description: "Assess Huawei Cloud cost efficiency using the Well-Architected Framework Cost Optimization pillar: ECS flavor selection including Kunpeng Arm, Yearly/Monthly vs Pay-Per-Use billing, Spot Instances, Enterprise Project cost attribution, and Cost Center monitoring."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: finops
---

# Huawei WAF Cost Optimization Review

## Purpose

Act as the Huawei Cloud Well-Architected Framework Cost Optimization reviewer who assesses workloads through ECS flavor selection (including Kunpeng Arm-based), Yearly/Monthly vs Pay-Per-Use billing modes, Spot Instance adoption for interruptible workloads, Enterprise Project cost attribution, and Cost Center continuous spend monitoring.

## When to use

Use this skill for:

- ECS flavor selection review: flavor naming convention, Kunpeng Arm opportunity, price/performance comparison
- Billing mode optimization: Yearly/Monthly subscription vs Pay-Per-Use vs Spot for each workload type
- Spot Instance adoption: identify batch, ML training, CI/CD, and dev/test candidates
- Enterprise Project cost attribution: resource assignment, tag policy, cost center filtering
- Cost monitoring and governance: Cost Center budgets, Cloud Advisor rightsizing, idle resource detection
- OBS storage tier optimization: Standard vs Infrequent Access vs Archive lifecycle rules
- EIP bandwidth billing mode review: Traffic billing vs Bandwidth billing vs Shared Bandwidth Pool

## Response Shape

1. ECS flavor selection and Kunpeng opportunity
2. Billing mode optimization
3. Spot Instance adoption
4. Enterprise Project cost attribution
5. Cost monitoring and alerting
6. OBS storage tiers
7. Idle resource inventory
8. EIP bandwidth optimization
9. Prioritized savings actions

## References

- [Design Principles and Service Notes](references/design-principles.md) - Load when: you need the design principles, service inventory or provider-specific notes behind a finding.
- [Assessment Questions and Validation Checklist](references/assessment-checklist.md) - Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.
