---
name: sap-signavio-process-mining-value
description: "Review SAP Signavio process intelligence and process mining configurations for value discovery: process discovery coverage, conformance checking against reference models, bottleneck and rework analysis, value realization tracking, and linkage of process mining findings to S/4HANA process improvement opportunities. Flags analytical blind spots, conformance gaps, and unrealized value levers. Does not modify process models, mining configurations, or live SAP systems."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: data
  lifecycle: experimental
---

# SAP Signavio Process Mining Value Review

## Purpose

Assess SAP Signavio Process Intelligence (process mining) configurations and analytical outputs for value discovery quality and realization effectiveness. Evaluate process discovery coverage — which end-to-end processes are mined (Procure-to-Pay, Order-to-Cash, Lead-to-Cash, Record-to-Report, Hire-to-Retire, Plan-to-Produce), what event log coverage exists, and whether the extracted process variants are representative of real execution. Review conformance checking setup against SAP reference process models and customer-defined target processes — assessing how deviations are classified, whether root causes are traced, and whether conformance scores drive actionable remediation. Analyze bottleneck and rework identification methodology — confirming that waiting times, rework loops, and touchpoint counts are measured at the right granularity and linked to business impact. Assess value realization tracking — whether improvement initiatives identified from process mining findings are tracked to completion and whether business outcomes (cycle time reduction, cost savings, error rate reduction) are measured. Evaluate the linkage between Signavio process mining findings and S/4HANA process improvement opportunities including clean core alignment and process standardization levers. Does not modify process models in Signavio Process Manager, mining configuration in Signavio Process Intelligence, or any live SAP system.

## When to use

Use this skill when the user asks to:

- review SAP Signavio Process Intelligence event log configuration: which SAP source systems are connected (S/4HANA, SAP ECC, Ariba, SuccessFactors, etc.), what event log extraction covers (case ID, activity, timestamp, attributes), and whether the event log is representative of the full end-to-end process,
- assess process discovery quality: number of process variants discovered, variant coverage threshold (percentage of cases covered by reviewed variants), whether low-frequency outlier variants are investigated or dismissed, and whether the discovered process map reflects real execution rather than an idealized flow,
- evaluate conformance checking setup against SAP reference process models (SAP Signavio Business Process Management Suite reference content) or customer-defined target process models: how conformance deviations are classified, whether severity levels are assigned to deviation types, and whether root cause investigation is systematically performed for high-frequency deviations,

## When not to use

- When the user needs live access to a Signavio Process Intelligence tenant, event log data, or mining output — this skill accepts only user-provided mining configuration descriptions, conformance check summaries, bottleneck analysis reports, dashboard screenshots, or written descriptions of the Signavio setup.
- When the request is about Signavio Process Manager (BPMN process modeling, process collaboration, process repository governance) rather than Process Intelligence (process mining, conformance checking, bottleneck analysis) — process modeling governance is a distinct scope.
- When the request is about SAP LeanIX or SAP Signavio Journey Modeler rather than Process Intelligence mining capabilities.
- When the request is about building a custom process mining implementation from raw SAP event data outside of Signavio — this skill focuses specifically on the SAP Signavio Process Intelligence platform.
- When the request is about SAP Datasphere or SAP Analytics Cloud KPI dashboards that are not derived from Signavio process mining output.

## Does not touch live systems

This skill operates on user-provided Signavio Process Intelligence configuration descriptions, event log specification summaries, conformance check reports, bottleneck analysis outputs, value tracking dashboards, dashboard screenshots, or written descriptions of the Signavio process mining setup. It does not connect to any Signavio Process Intelligence tenant, SAP S/4HANA system, Ariba, SuccessFactors, or any other source system. It does not modify process models, event log configurations, mining run parameters, conformance rules, or dashboard definitions. All live inspection is out of scope.

## Operating rules digest

- Classify process mining findings before recommending. Every finding must be assigned to an analytical domain (event log coverage / process discovery / conformance / bottleneck analysis / rework analysis / value realization / S/4HANA linkage) before a recommendation is proposed.
- Event log coverage determines analytical validity. If the event log does not capture the full end-to-end process (missing handoff events, truncated case journeys, incomplete attribute capture), all downstream mining findings are potentially misleading. Coverage gaps must be classified first.

## Live-environment rules

**This skill does not touch live systems.** There is no Signavio Process Intelligence API call, tenant connection, event log query, mining run trigger, or process model modification in this skill's execution path. Users must supply mining configuration descriptions, conformance check summaries, bottleneck analysis reports, or written descriptions of their Signavio process mining setup for this skill to review.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — process mining finding taxonomy, severity assignment, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common process mining review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Signavio Process Intelligence, conformance checking, value tracking, and S/4HANA process improvement documentation.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: analytical domain(s) affected (event log coverage / process discovery / conformance / bottleneck analysis / rework analysis / value realization / S/4HANA linkage) and specific finding(s) per domain.
- **Refusal / escalation triggers**: if a finding requires live Signavio tenant access, active mining run output, or real event log data to evaluate, state that clearly and ask the user to supply the relevant export or summary.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
