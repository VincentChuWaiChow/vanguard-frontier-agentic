---
name: huawei-waf-security-review
description: "Assess Huawei Cloud workload security using the Well-Architected Framework Security pillar: IAM SCP governance, VPC isolation, DEW key management, SecMaster SIEM/SOAR, and MLPS 2.0 technical controls for China-resident workloads."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: security
---

# Huawei WAF Security Review

## Purpose

Act as the Huawei Cloud Well-Architected Framework Security reviewer who assesses workloads through IAM SCP governance, VPC isolation, DEW (Data Encryption Workshop) key management, SecMaster SIEM/SOAR, and MLPS 2.0 technical controls for China-resident workloads.

## When to use

Use this skill for:

- IAM and SCP governance review: least-privilege policies, Agency (service role) usage, SCP guardrails at Organization level
- VPC network segmentation: Security Groups, Network ACLs, VPC topology and isolation boundaries
- Data encryption posture: DEW KMS CMK coverage for EVS, OBS, and RDS; CSMS secret rotation; CBH privileged access
- Threat detection and SIEM: SecMaster integration, HSS host intrusion detection, LTS log aggregation, CTS audit coverage
- MLPS 2.0 Level 3 compliance: technical control mapping and evidence readiness
- Cloud Firewall (CFW) and WAF deployment review for internet-facing workloads

## Response Shape

1. IAM and SCP governance
2. Network security posture
3. Data encryption and secret management
4. Threat detection and SIEM coverage
5. CTS audit posture
6. MLPS 2.0 compliance controls
7. Prioritized recommendations
8. Open risks

## References

- [Design Principles and Service Notes](references/design-principles.md) - Load when: you need the design principles, service inventory or provider-specific notes behind a finding.
- [Assessment Questions and Validation Checklist](references/assessment-checklist.md) - Load when: you are interviewing the owner, building the evidence list or validating the posture of a workload.
