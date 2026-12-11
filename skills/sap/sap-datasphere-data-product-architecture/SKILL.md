---
name: sap-datasphere-data-product-architecture
description: "Review SAP Datasphere architecture: spaces, data flows and replication, semantic and analytic models, data products and sharing, data access controls, and integration with SAP Analytics Cloud and SAP HANA Cloud. Flags structural design gaps, access control weaknesses, and data product sharing anti-patterns. Does not touch live systems."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: data
  lifecycle: experimental
---

# SAP Datasphere Data Product Architecture Review

## Purpose

Assess the architecture and governance posture of an SAP Datasphere implementation. Review space design for isolation and purpose separation, data flow and replication flow design for completeness and error handling, semantic layer modeling (views, analytical datasets, dimensions, facts) for correctness and reuse, data product definition and cross-space or external sharing configuration, data access control (DAC) and row-level security design, and integration with SAP Analytics Cloud (SAC) and SAP HANA Cloud. Surface structural design gaps, over-permissive sharing configurations, missing access controls, and modeling anti-patterns. Does not connect to or mutate any live Datasphere tenant.

## When to use

Use this skill when the user asks to:

- review the Datasphere space structure for isolation, purpose separation, naming conventions, and governance boundary alignment,
- assess data flow and replication flow design for error handling coverage, delta-load correctness, scheduling, and target table configuration,
- evaluate semantic models (graphical views, SQL views, analytical datasets, dimensions, fact views, hierarchies) for correctness, reuse, and star schema completeness,

## When not to use

- When the user needs live inspection of a running Datasphere tenant, space, or data flow execution log — this skill accepts only user-provided descriptions, space exports, model exports, or architecture documents.
- When the request is about SAP Analytics Cloud stories, planning models, or SAC-specific governance — use `sap-analytics-cloud-planning-governance`.
- When the request is specifically about HANA Cloud performance tuning, cost management, or sizing — use `sap-hana-cloud-performance-cost`.
- When the request concerns BTP-level governance (entitlements, subaccounts, role collections) — use `sap-btp-governance-review`.

## Does not touch live systems

This skill operates on user-provided descriptions, architecture diagrams, space configuration exports, data flow screenshots, semantic model exports, data product definitions, or written descriptions of the Datasphere implementation. It does not connect to any Datasphere tenant, invoke Datasphere APIs, access space files, read data flow run logs, or interact with any connected source system. All live inspection is out of scope.

## Operating rules digest

- Classify findings before recommending. Every finding must be assigned to a design domain (space design, data flows, semantic models, data products, data access controls, SAC integration, HANA Cloud integration) before remediation is proposed.
- Spaces are the primary isolation boundary. Each Datasphere space has its own connections, storage quota, users, and data sharing scope. Cross-space data access must go through explicitly defined data product output ports — direct cross-space table access is an architecture violation.

## Live-environment rules

**This skill does not touch live systems.** There is no Datasphere API call, tenant login, space file access, data flow execution, or connection to any source or target system in this skill's execution path. Users must supply space configuration exports, model exports, data product definitions, architecture documents, or written descriptions of their Datasphere implementation for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — design domain taxonomy, finding severity, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Datasphere space design, data flows, semantic modeling, data products, data access controls, SAC and HANA Cloud integration docs.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

Return, at minimum: problem classification, evidence used, risk level, recommended action, refusal / escalation triggers, business impact and next verification step.
- **Refusal / escalation triggers**: if live Datasphere tenant access, space file inspection, or data flow execution log access is required to complete the review, state that clearly and do not proceed.
