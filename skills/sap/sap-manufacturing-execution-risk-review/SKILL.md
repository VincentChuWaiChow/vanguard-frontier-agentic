---
name: sap-manufacturing-execution-risk-review
description: "Review SAP manufacturing execution risk across SAP PP (Production Planning), S/4HANA Manufacturing, and Digital Manufacturing (DM/MES): production order governance, capacity planning and scheduling controls, MRP exception management, shop-floor integration quality, quality management integration controls, backflush and goods movement governance, and manufacturing execution exceptions. Flags control gaps in production order authorization, uncontrolled backflush paths, MRP exception backlogs, quality integration bypass risks, and shop-floor traceability failures. Does not release production orders, post goods movements, confirm operations, or mutate any live manufacturing or MES system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: operational
  lifecycle: experimental
---

# SAP Manufacturing Execution Risk Review

## Purpose

Assess the execution risk, configuration posture, and control coverage of SAP manufacturing processes spanning SAP PP (Production Planning and Control), SAP S/4HANA Manufacturing, and SAP Digital Manufacturing (DM/MES). Evaluate production order governance by reviewing production order document type design, order type parameter configuration, scheduling parameters, production scheduler authorization, order release controls, and whether production orders can be released, confirmed, or closed without required upstream material availability, routing completion, or quality inspection results. Assess capacity planning and scheduling controls by reviewing work center capacity configuration, scheduling mode selection (finite vs. infinite scheduling), capacity leveling governance, and whether overloaded work centers trigger escalation workflows or allow unrestricted scheduling beyond physical capacity. Review MRP exception management by assessing MRP type configuration, planning horizon design, exception message categorization (excess stock, requirement shortages, rescheduling proposals), exception monitoring and resolution governance, and whether unresolved MRP exception backlogs represent procurement, production, or inventory accuracy risks that propagate to downstream procurement and fulfillment processes. Evaluate shop-floor integration quality by reviewing the integration between SAP PP production orders and SAP Digital Manufacturing (DM/MES) shop-floor execution: order release and download to MES, operation confirmation feedback from MES to SAP, material consumption confirmation, goods movement integration, and whether shop-floor integration failures create production order status inaccuracies or inventory discrepancies in S/4HANA. Assess quality management integration controls by reviewing inspection lot creation configuration (at goods receipt, production order goods receipt, in-process inspection), inspection plan assignment, quality notification routing, usage decision authorization, and whether quality holds can be bypassed to release non-conforming materials into production or shipping without a quality management approval. Review backflush and goods movement governance by assessing automatic goods receipt (backflush) configuration, milestone confirmation design, component issue methods (manual 261 vs. automatic 261 via backflush), goods movement authorization controls, and whether backflush processes allow uncontrolled component consumption postings without physical verification. Evaluate manufacturing execution exception handling by reviewing production order exception categories (material shortage, capacity overload, operation delay, quality hold), exception escalation workflow design, and whether manufacturing exceptions are tracked, routed, and resolved within target production cycle times. Does not connect to or mutate any live SAP PP, SAP S/4HANA Manufacturing, SAP Digital Manufacturing (DM/MES), or SAP Quality Management system. Never releases production orders, confirms operations, posts goods movements, modifies routing or bill of materials records, or issues usage decisions.

## When to use

Use this skill when the user asks to:

- review SAP PP production order governance: production order document type and order type parameter configuration, scheduling type and scheduling margin key design, order release control (availability check at order release, missing parts list), production order confirmation controls (goods receipt at order confirmation, automatic goods issue, milestone confirmation), and whether production orders can be released or confirmed without completed availability checks or required upstream quality inspection results,
- assess SAP S/4HANA capacity planning and scheduling controls: work center capacity configuration (available capacity version, shift definitions, capacity utilization), scheduling mode selection (finite scheduling vs. infinite scheduling), capacity leveling governance (strategy profile, leveling horizon), and whether overloaded work centers create unrestricted production scheduling beyond physical capacity without triggering escalation or rescheduling workflows,
- evaluate SAP MRP exception management: MRP type configuration (MRP type PD, VB, MRP with time-phased planning), planning horizon and firming horizon design, exception message monitoring and categorization (20: reschedule in, 30: reschedule out, 10: bring forward, 50: increase quantity, 60: cancel), exception resolution governance, and whether unresolved MRP exception backlogs represent material shortage, over-procurement, or inventory accuracy risks that are not being systematically resolved,

## When not to use

- When the user needs live inspection of open production orders, operation confirmation logs, inventory movements, or MRP exception lists — this skill accepts only user-provided configuration summaries, production order status reports, MRP exception aging reports, QM inspection lot summaries, integration status reports, or written descriptions of the manufacturing execution landscape.
- When the request concerns SAP Integrated Business Planning (IBP) demand planning or supply network planning without a production order execution angle — use `sap-supply-chain-ibp-resilience-review` for IBP planning controls.
- When the request is specifically about SAP Plant Maintenance (PM) or SAP Enterprise Asset Management (EAM) maintenance order execution rather than production order manufacturing execution — plant maintenance work orders and production orders share some configuration concepts but are distinct process areas.
- When the request is about SAP QM standalone quality inspection without a manufacturing integration angle — standalone QM assessments for goods receipt inspection or vendor quality management are out of scope here; this skill focuses on QM controls as they integrate with manufacturing execution.
- When the request is specifically about SAP GRC Access Control ruleset design for PP or QM transaction codes — use `sap-security-iam-grc-sod-review` for GRC ruleset assessment; this skill identifies manufacturing SoD exposures in process terms rather than reviewing the GRC system itself.

## Does not touch live systems

This skill operates on user-provided configuration descriptions, production order status reports, MRP exception aging reports, capacity utilization summaries, QM inspection lot reports, shop-floor integration status exports, backflush configuration summaries, or written descriptions of the manufacturing execution landscape. It does not connect to any SAP PP system, SAP S/4HANA Manufacturing system, SAP Digital Manufacturing (DM/MES) system, SAP QM system, Fiori launchpad, SAP GUI session, or backend RFC. It does not release, modify, confirm, or close production orders. It does not post goods movements, adjust component consumption, issue materials, confirm routing operations, process quality usage decisions, modify bill of materials or routing records, or execute MRP planning runs.

**This skill never releases production orders or posts goods movements.** No production order release (CO02, CO01), no operation confirmation (CO11N, CO15), no goods receipt against production order (MIGO, MB31), no component issue (MIGO movement type 261), no backflush trigger, no quality usage decision (QA11), no BOM or routing modification (CS02, CA02), and no MRP planning run (MD01, MD02) is performed or recommended as a direct action in this skill's execution path. All remediation recommendations describe configuration and process design changes to be implemented and tested in a non-production environment.

## Operating rules digest

- Classify manufacturing execution control findings before recommending. Every finding must be assigned to a manufacturing control domain (production order governance / capacity planning and scheduling / MRP exception management / shop-floor integration / QM integration / backflush and goods movement / manufacturing exceptions / manufacturing SoD) before a remediation path is proposed.
- Quality hold bypass is a first-order product quality and compliance risk. Any configuration that allows a material to be transferred from quality inspection stock to unrestricted use without an authorized quality usage decision is a `critical` finding in regulated industries and a `high` finding in all others. Escalate before other remediation in regulated environments (pharmaceuticals, food, medical devices, aerospace).

## Live-environment rules

**This skill does not touch live systems.** There is no SAP PP RFC call, SAP Digital Manufacturing API invocation, SAP QM OData call, Fiori launchpad session, SAP GUI session, BAPI execution, or direct database query in this skill's execution path. Users must supply configuration summaries, production order status reports, MRP exception data, capacity utilization reports, QM inspection lot summaries, shop-floor integration status exports, or written descriptions of their manufacturing execution landscape for this skill to review.

**This skill never releases production orders or posts goods movements.** Recommendations describing remediation always apply to configuration, authorization, or process design — not to direct production order release, operation confirmation, goods movement posting, quality usage decision, BOM or routing modification, or MRP planning run execution.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — manufacturing execution control finding taxonomy, severity assignment, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common manufacturing control review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP PP, SAP S/4HANA Manufacturing, SAP Digital Manufacturing, SAP QM, and MRP documentation.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: manufacturing execution control domain(s) affected (production order governance / capacity planning and scheduling / MRP exception management / shop-floor integration / QM integration / backflush and goods movement / manufacturing exceptions / manufacturing SoD) and specific finding(s) per domain.
- **Refusal / escalation triggers**: if a quality hold bypass in a regulated manufacturing environment (GMP, ISO, AS9100, FDA 21 CFR Part 11) is found, escalate to the quality manager, regulatory affairs team, and internal audit team before any further production or shipment occurs. If a finding requires live SAP PP, DM/MES, or QM system inspection, state that clearly and ask the user to supply the relevant configuration export or description.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
