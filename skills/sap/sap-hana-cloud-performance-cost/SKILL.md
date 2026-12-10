---
name: sap-hana-cloud-performance-cost
description: "Review SAP HANA Cloud performance and cost posture: instance sizing and elasticity, performance modeling (column store, indexes, partitioning, query execution plans), cost management (compute and storage scaling, auto-stop, tier selection), and monitoring (expensive statements, thread sampling, workload classes). Flags sizing risks, modeling anti-patterns, cost governance gaps, and monitoring blind spots. Does not touch live systems."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: data
  lifecycle: experimental
---

# SAP HANA Cloud Performance and Cost Review

## Purpose

Assess the performance architecture and cost governance posture of an SAP HANA Cloud implementation. Review instance sizing and elasticity configuration, data modeling for performance (column store vs. row store usage, partitioning strategy, index design, materialized views), query execution plan analysis (EXPLAIN PLAN, SQL Plan Cache, expensive statement trace), cost management controls (compute scaling, storage tier selection, auto-stop configuration), and monitoring coverage (workload classes, thread sampling, key performance views). Surface sizing risks, data modeling anti-patterns, query performance bottlenecks, cost governance gaps, and monitoring blind spots. Does not connect to or mutate any live HANA Cloud instance.

## When to use

Use this skill when the user asks to:

- review HANA Cloud instance sizing decisions (vCPU, memory, storage) against workload characteristics and expected concurrency,
- assess elasticity configuration: scale-out node design, dynamic tiering, compute unit auto-scaling, and scheduled scaling for predictable peak loads,
- evaluate column store data modeling decisions: table partitioning (range, hash, round-robin), sort-column selection for delta compression, index type selection (inverted index, composite inverted index, full text index), and row store vs. column store table type choices,

## When not to use

- When the user needs live inspection of a running HANA Cloud instance, live system views, or query plan output from an active connection — this skill accepts only user-provided EXPLAIN PLAN output, trace exports, monitoring screenshots, or architecture descriptions.
- When the request is about Datasphere semantic modeling or data product architecture built on top of HANA Cloud — use `sap-datasphere-data-product-architecture`.
- When the request is about SAP Analytics Cloud models connected to HANA Cloud via live connection — use `sap-analytics-cloud-planning-governance` for the SAC side.
- When the request concerns BTP-level entitlement or capacity governance for the HANA Cloud service instance — use `sap-btp-governance-review`.

## Does not touch live systems

This skill operates on user-provided descriptions, EXPLAIN PLAN output, SQL Plan Cache exports, expensive statement trace results, architecture documents, monitoring screenshots, or written descriptions of the HANA Cloud configuration. It does not connect to any HANA Cloud instance, execute SQL, invoke HANA Cloud APIs, access the SAP HANA Cloud Central console, or access any connected source or consumer system. All live inspection is out of scope.

## Operating rules digest

- Classify findings before recommending. Every finding must be assigned to a review domain (sizing and elasticity, data modeling, query performance, SQLScript, cost management, monitoring) before remediation is proposed.
- Column store is the default for analytic workloads; row store is for high-throughput transactional lookups on small tables. Every table type choice must be justified by workload type. Column store tables on high-frequency single-row OLTP paths, and row store tables on large analytic scan workloads, are both architectural risks.

## Live-environment rules

**This skill does not touch live systems.** There is no HANA Cloud SQL connection, instance API call, HANA Cloud Central console access, system view query, or SQLScript execution in this skill's execution path. Users must supply EXPLAIN PLAN output, SQL Plan Cache exports, expensive statement trace results, monitoring view query results, or written descriptions of their HANA Cloud implementation for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — review domain taxonomy, finding severity, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP HANA Cloud sizing, modeling, partitioning, indexing, cost management, SQLScript, and monitoring docs.
- [Context7 framework docs](references/context7-framework-docs.md) — SAP HANA Cloud SQL and SQLScript reference for EXPLAIN PLAN, plan profiler, and column store hint guidance (supplementary; use when SQL statement or SQLScript procedure analysis is in scope).
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

Return, at minimum: problem classification, evidence used, risk level, recommended action, refusal / escalation triggers, business impact and next verification step.
- **Refusal / escalation triggers**: if live HANA Cloud instance access, SQL execution, or system view query is required to complete the review, state that clearly and do not proceed.
