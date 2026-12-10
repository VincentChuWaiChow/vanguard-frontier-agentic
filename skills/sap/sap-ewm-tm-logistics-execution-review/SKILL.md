---
name: sap-ewm-tm-logistics-execution-review
description: "Review SAP Extended Warehouse Management (EWM) and Transportation Management (TM) execution risk: warehouse process type design, wave and task management controls, slotting and bin assignment governance, freight order and carrier management, dock and yard management controls, shipment execution exception handling, and integration quality with SAP S/4HANA. Flags control gaps in warehouse execution flows, unauthorized goods movement paths, freight settlement leakage, carrier assignment governance weaknesses, and unresolved logistics exceptions. Does not post goods movements, confirm warehouse tasks, release freight orders, or mutate any live EWM or TM system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: operational
  lifecycle: experimental
---

# SAP EWM TM Logistics Execution Review

## Purpose

Assess the execution risk, configuration posture, and control coverage of SAP Extended Warehouse Management (EWM) and SAP Transportation Management (TM) implementations integrated with SAP S/4HANA. Evaluate warehouse process type design by reviewing EWM process types, warehouse process steps, document type configuration, activity area assignments, and whether the warehouse process model supports the required throughput and exception handling without creating unauthorized goods movement paths. Assess wave and task management controls by reviewing wave template design, wave release authorization, task creation rules, task assignment and confirmation controls, labor management integration, and whether tasks can be confirmed without physical goods movement verification. Evaluate slotting and bin assignment governance by reviewing slotting profile configuration, storage type and section search strategy design, bin capacity management, and whether bin assignment logic prevents over-packing, unauthorized bin access, or goods location discrepancies. Review freight order and carrier management controls in SAP TM by assessing freight order document type design, carrier selection rule configuration, routing determination, freight agreement and rate management, carrier assignment authorization, subcontracting controls, and whether unauthorized carrier assignment or freight rate deviation is possible. Assess dock and yard management controls by reviewing dock appointment scheduling governance, yard management zone configuration, gate in/gate out process design, and whether dock and yard processes provide traceability for goods arrival and departure without creating undetected discrepancy paths. Evaluate shipment execution exception handling by reviewing freight unit and freight order exception workflows, proof of delivery (POD) processing controls, claims management configuration, and whether logistics exceptions are tracked, routed, and resolved within target cycle times. Assess EWM–S/4HANA and TM–S/4HANA integration quality by reviewing transfer order and goods movement integration, delivery and shipment document flow, inbound and outbound delivery processing controls, and whether integration failures create inventory accuracy gaps or undetected goods movements in the S/4HANA inventory ledger. Does not connect to or mutate any live SAP EWM, SAP TM, or SAP S/4HANA Inventory system. Never posts goods movements, confirms warehouse tasks, releases freight orders, or creates or modifies shipment documents.

## When to use

Use this skill when the user asks to:

- review SAP EWM warehouse process type configuration: process type and process step design, document type assignment, activity area and warehouse process step sequencing, queue assignment for picking, packing, and putaway, and whether the warehouse process model prevents unauthorized goods movements or bypasses of required confirmation steps,
- assess SAP EWM wave and task management controls: wave template design (wave creation rules, release rules, grouping criteria), wave release authorization, task type assignment, task interleaving configuration, task confirmation controls, labor management integration, and whether tasks can be confirmed without corresponding physical verification or scanning,
- evaluate SAP EWM slotting and bin assignment: slotting profile configuration, storage section search strategy design, mixed storage restrictions, bin capacity and quantity limits, and whether the bin assignment logic prevents over-packing, unauthorized bin usage, or goods location discrepancies that would cause inventory accuracy failures,

## When not to use

- When the user needs live inspection of open warehouse tasks, freight orders, carrier assignment logs, or inventory postings — this skill accepts only user-provided configuration summaries, wave analysis reports, inventory discrepancy reports, freight exception logs, carrier assignment reports, or written descriptions of the EWM/TM landscape.
- When the request concerns SAP S/4HANA Inventory Management (IM) MIGO goods movements in the standard MM/IM model without an EWM integration angle — use `sap-finance-fico-controls-review` or a dedicated MM skills resource for standard inventory management controls.
- When the request is about SAP Ariba supplier logistics contracts or procurement-driven freight sourcing without an SAP TM execution angle — use `sap-procurement-ariba-value-leakage-review` for procurement and supplier contracting controls.
- When the request concerns SAP IBP supply chain network planning or demand sensing without a warehouse or transportation execution angle — use `sap-supply-chain-ibp-resilience-review` for IBP planning controls.
- When the request is specifically about SAP GRC Access Control ruleset design for EWM or TM transaction codes — use `sap-security-iam-grc-sod-review` for GRC ruleset assessment; this skill identifies logistics execution SoD exposures in process terms rather than reviewing the GRC system itself.

## Does not touch live systems

This skill operates on user-provided configuration descriptions, wave analysis reports, inventory discrepancy summaries, freight order exception logs, carrier assignment reports, slotting configuration exports, dock appointment scheduling summaries, EWM/TM integration status reports, or written descriptions of the logistics execution landscape. It does not connect to any SAP EWM system, SAP TM system, SAP S/4HANA Inventory Management system, Fiori launchpad, SAP GUI session, or backend RFC. It does not post goods movements, confirm warehouse tasks, release or modify freight orders, create or cancel delivery documents, adjust inventory quantities, or process proof of delivery.

**This skill never posts goods movements or releases freight orders.** No transfer order creation or confirmation, no goods receipt or goods issue posting, no freight order release or modification, no carrier assignment or substitution, no dock appointment creation, and no inventory quantity adjustment is performed or recommended as a direct action in this skill's execution path. All remediation recommendations describe configuration and process design changes to be implemented and tested in a non-production environment.

## Operating rules digest

- Unauthorized goods movement confirmation is a first-order inventory integrity risk. Any warehouse task confirmation path that does not require physical scanning verification or supervisor override approval for quantity deviations is a `high` inventory accuracy finding.

## Live-environment rules

**This skill does not touch live systems.** There is no SAP EWM RFC call, SAP TM OData API invocation, Fiori launchpad session, SAP GUI session, BAPI execution, or direct database query in this skill's execution path. Users must supply configuration summaries, wave analysis reports, inventory discrepancy data, freight exception logs, carrier assignment reports, integration status summaries, or written descriptions of their EWM and TM landscape for this skill to review.

**This skill never posts goods movements or releases freight orders.** Recommendations describing remediation always apply to configuration, authorization, or process design — not to direct goods movement posting, transfer order confirmation, freight order release, carrier assignment, inventory adjustment, or proof of delivery processing.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — EWM/TM control finding taxonomy, severity assignment, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common EWM/TM control review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP Extended Warehouse Management, SAP Transportation Management, and S/4HANA Logistics integration documentation.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.
- [Operating rules](references/operating-rules.md) — Load when classifying findings, assigning severity or sequencing steps.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Response minimum](references/response-minimum.md) — Load when composing the final response (full field definitions).

## Response minimum

Return, at minimum: problem classification, evidence used, risk level, recommended action, refusal / escalation triggers, business impact and next verification step.
- **Refusal / escalation triggers**: if an undetected goods movement bypass path or combined inventory fraud authorization is found, escalate to the warehouse operations manager, internal audit team, and S/4HANA inventory controller before any further warehouse or transportation transactions are processed. If a finding requires live EWM or TM system inspection, state that clearly and ask the user to supply the relevant configuration export or description.
