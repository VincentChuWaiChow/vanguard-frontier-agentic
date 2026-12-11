---
name: gcp-waf-reliability-review
description: "Evaluate GCP workload reliability against the Google Cloud Well-Architected Framework reliability pillar — covering SLOs/error budgets, HA topology, horizontal scalability, observability, graceful degradation, failure testing, data recovery, and postmortems. Use when assessing availability requirements, designing resilient architectures, or auditing a GCP workload for reliability gaps."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-05-09"
  category: resilience
---

# GCP WAF Reliability Review

## Purpose

Evaluate GCP workload reliability against the Google Cloud Well-Architected Framework (WAF) reliability pillar. This skill supports consistent performance, resilience to failures, and graceful recovery for workloads running on GCP.

## When to use

Use this skill for:

- Assessing availability requirements and SLO definitions for a workload
- Designing highly available, resilient architectures on GCP
- Auditing a workload against the nine WAF reliability principles
- Evaluating redundancy topology, observability coverage, and failure testing maturity
- Reviewing postmortem culture and data recovery practices

## WAF Reliability Pillar Overview

The GCP Well-Architected Framework reliability pillar provides guidance across nine core principles. Together they ensure workloads deliver consistent performance to users, remain resilient under fault conditions, and recover gracefully from both partial and complete failures. The pillar emphasizes user-experience-driven SLOs, error budget discipline, horizontal scalability, and continuous improvement through postmortems.

## References

- [Principles and relevant GCP products](references/principles-and-products.md): load when auditing against each WAF principle or naming GCP products that support it.
- [Assessment question bank](references/assessment-question-bank.md): load when running the structured assessment interview.
- [Validation checklist](references/validation-checklist.md): load when validating a workload against the checklist items.

## Response Shape

1. **Scope** — workload name, GCP resource hierarchy scope, evidence level (live / sanitized / documentation-based / inference)
2. **SLO/SLI Assessment** — review of SLI definitions, SLO targets, error budget tracking, and alerting calibration
3. **HA Topology Review** — evaluation of redundancy patterns, load balancing configuration, and zone/region coverage
4. **Observability Gaps** — missing metrics, alerts, dashboards, or tracing coverage that reduce incident detection capability
5. **Failure Testing Status** — game day schedule, chaos experiment coverage, runbook validation status
6. **Recommendations** — ordered by reliability risk (Critical / High / Medium / Low), each with minimum required change, validation step, and rollback procedure
7. **Open Risks** — items that could not be assessed due to missing evidence, with recommended evidence to gather
