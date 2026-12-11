---
name: sap-supply-chain-ibp-resilience-review
description: "Review SAP Integrated Business Planning (IBP) and supply chain resilience posture: demand and supply planning configuration, Sales and Operations Planning (S&OP) process governance, inventory optimization and safety stock logic, statistical forecast accuracy and bias, IBP control tower alerts and exception management, scenario planning design, and supply chain risk coverage. Flags planning gaps, forecast blind spots, inventory policy misalignments, alert fatigue risks, and scenario planning deficiencies. Does not modify planning data, run supply plans, or mutate any live IBP system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: data
  lifecycle: experimental
---

# SAP Supply Chain IBP Resilience Review

## Purpose

Assess the planning configuration quality and supply chain resilience posture of SAP Integrated Business Planning (IBP) deployments. Evaluate demand planning configuration including statistical forecasting model selection, causal factors and promotions planning setup, lifecycle planning design, and consensus demand planning process governance. Assess supply planning configuration including capacity constraint modeling, network design alignment, supply heuristics and optimizer settings, and multi-echelon replenishment logic. Review Sales and Operations Planning (S&OP) process governance by evaluating S&OP cycle design in IBP for S&OP, meeting cadence governance, escalation and decision authority configuration, and plan version management. Analyze inventory optimization logic by reviewing safety stock calculation methods, service level target configuration, inventory stratification, and slow-moving or excess inventory monitoring. Assess statistical forecast accuracy and bias by reviewing error metric configuration (MAPE, WMAPE, bias), forecast accuracy dashboards, outlier correction process design, and whether forecast error drives planning model improvement. Evaluate IBP control tower alert design and exception management by reviewing alert rule completeness, alert threshold configuration, alert routing and ownership, and exception resolution governance to identify alert fatigue risks and coverage blind spots. Review scenario planning design by assessing what-if scenario configuration, scenario comparison capability, and whether scenario planning is integrated with the S&OP decision process. Does not connect to or mutate any live SAP IBP tenant, supply planning data, or integrated SAP S/4HANA system. Never modifies demand plans, supply plans, inventory targets, or control tower alert configurations.

## When to use

Use this skill when the user asks to:

- review SAP IBP demand planning configuration: statistical forecasting algorithm selection (ARIMA, exponential smoothing, croston for intermittent demand), causal factor and promotions planning setup, lifecycle planning for new product introduction and end-of-life, consensus demand planning process design, and forecast override governance,
- assess SAP IBP supply planning design: supply planning heuristic or optimizer configuration, capacity constraint modeling completeness (machine, labor, transport), network design alignment with physical supply chain, multi-echelon replenishment logic, and supply plan exception handling for capacity violations or supply shortfalls,
- evaluate SAP IBP for S&OP process governance: S&OP cycle and review meeting design, plan version management and version control configuration, collaborative review participation coverage, escalation and decision authority configuration, and whether the S&OP process produces a single consensus plan or competing plan versions,

## When not to use

- When the user needs live inspection of SAP IBP planning data, active supply plans, demand forecasts, or control tower alerts — this skill accepts only user-provided configuration descriptions, planning parameter exports, accuracy metric reports, alert rule summaries, scenario descriptions, or written descriptions of the IBP landscape.
- When the request is about SAP S/4HANA Production Planning (PP) or Manufacturing Execution (ME) execution-level scheduling without a supply chain planning resilience angle — this skill focuses on IBP planning configuration and resilience, not production shop floor execution.
- When the request is about SAP Transportation Management (TM) route optimization or freight cost management rather than supply planning resilience — TM is a distinct execution platform.
- When the request concerns SAP Ariba procurement sourcing event design or SAP S/4HANA Procurement processes without an IBP supply planning integration angle — use `sap-procurement-ariba-value-leakage-review` for procurement-specific assessment.
- When the request is about SAP Analytics Cloud (SAC) advanced analytics modeling or data science pipeline design for demand forecasting outside the IBP platform — use a dedicated SAC or analytics skill.

## Does not touch live systems

This skill operates on user-provided configuration descriptions, planning parameter exports, S&OP process documentation, forecast accuracy metric reports, inventory policy summaries, control tower alert rule descriptions, scenario planning configuration notes, or written descriptions of the IBP and supply chain planning landscape. It does not connect to any SAP IBP tenant, SAP S/4HANA system, IBP Excel add-in session, IBP Fiori launchpad, or SAP Analytics Cloud. It does not create, modify, approve, or publish demand plans, supply plans, inventory targets, alert rules, or scenario configurations. All live inspection is out of scope.

**This skill never modifies planning data.** No demand plan creation or modification, no supply plan run, no inventory target change, no alert configuration update, and no scenario activation is performed or recommended as a direct action in this skill's execution path. All remediation recommendations describe configuration and process design changes to be implemented and tested in a non-production IBP tenant before promoting to production.

## Operating rules digest

- Classify resilience findings before recommending. Every finding must be assigned to a planning domain (demand planning / supply planning / S&OP governance / inventory optimization / forecast accuracy / control tower / scenario planning / resilience coverage) before a remediation path is proposed.
- Forecast bias is a first-order planning quality signal. Persistent systematic positive or negative bias in demand forecasts distorts supply plans, inventory targets, and S&OP decisions. Any confirmed forecast bias above a material threshold that is not being actively corrected is a `high` finding.

## Live-environment rules

**This skill does not touch live systems.** There is no SAP IBP API call, IBP Excel add-in session, Fiori OData request, SAP S/4HANA RFC invocation, or direct database query in this skill's execution path. Users must supply planning parameter exports, S&OP process documentation, forecast accuracy metric reports, inventory policy summaries, control tower alert rule descriptions, scenario planning configuration notes, or written descriptions of their IBP and supply chain planning landscape for this skill to review.

**This skill never modifies planning data.** Recommendations describing remediation always apply to configuration, planning parameter design, or process governance — not to direct demand plan modification, supply plan execution, inventory target change, or alert rule activation.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — IBP resilience finding taxonomy, severity assignment, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common IBP resilience review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP IBP demand and supply planning, S&OP, inventory optimization, control tower, and scenario planning documentation.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: IBP planning domain(s) affected (demand planning / supply planning / S&OP governance / inventory optimization / forecast accuracy / control tower / scenario planning / resilience coverage) and specific finding(s) per domain.
- **Refusal / escalation triggers**: if a finding requires live IBP tenant inspection (active plan versions, real-time control tower alerts, current forecast accuracy metrics), state that live inspection is out of scope and ask the user to supply the relevant export or description. If a resilience gap represents an immediate supply disruption risk, flag for supply chain leadership escalation.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
