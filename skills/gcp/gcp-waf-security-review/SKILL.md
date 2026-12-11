---
name: gcp-waf-security-review
description: "Evaluate GCP workload security posture against the Google Cloud Well-Architected Framework security pillar — covering zero trust, shift-left security, preemptive cyber defense, AI security governance, and regulatory compliance. Use when assessing architecture security requirements, designing security controls, or auditing a GCP workload against WAF security recommendations."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: security
---

# GCP WAF Security Review

## Purpose

Evaluate GCP workload security posture against the Google Cloud Well-Architected Framework (WAF) security pillar. This skill supports confidentiality, integrity, compliance, and privacy requirements for workloads running on GCP.

## When to use

Use this skill for:

- Assessing architecture security requirements against WAF recommendations
- Designing security controls and control gaps analysis
- Auditing a GCP workload against the seven WAF security principles
- Evaluating zero trust maturity, shift-left practices, and preemptive defense coverage
- Reviewing AI governance and regulatory compliance posture

## WAF Security Pillar Overview

The GCP Well-Architected Framework security pillar provides guidance across seven core principles. Together they enforce confidentiality (data is accessible only to authorized principals), integrity (data and systems are not tampered with), compliance (workloads meet regulatory obligations), and privacy (personal data is protected throughout its lifecycle).

## References

- [Principles and relevant GCP products](references/principles-and-products.md): load when auditing against each WAF principle or naming GCP products that support it.
- [Assessment question bank](references/assessment-question-bank.md): load when running the structured assessment interview.
- [Validation checklist](references/validation-checklist.md): load when validating a workload against the checklist items.

## Response Shape

1. **Scope** — workload name, GCP resource hierarchy scope, evidence level (live / sanitized / documentation-based / inference)
2. **Findings per principle** — assessment result for each of the seven WAF security principles, labeling confirmed gaps vs. inferences
3. **Prioritized recommendations** — ordered by risk severity (Critical / High / Medium / Low), each with minimum required change, validation step, and rollback procedure
4. **Open risks** — items that could not be assessed due to missing evidence, with recommended evidence to gather
