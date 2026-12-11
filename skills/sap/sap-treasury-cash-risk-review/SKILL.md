---
name: sap-treasury-cash-risk-review
description: "Review SAP Treasury and Risk Management (TRM) and Cash Management configurations: cash position and liquidity forecasting controls, bank account management (BAM) governance, in-house cash and payment factory design, hedge and exposure management controls, fraud prevention in payment processing, and segregation of duties across treasury operations. Flags control gaps in cash visibility, unauthorized payment release paths, hedge documentation deficiencies, bank account governance weaknesses, and fraud control bypass risks. Does not execute payments, trades, or hedges, and does not access any live treasury or banking system."
allowed-tools: Read Grep Glob WebSearch WebFetch
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-19"
  category: finance
  lifecycle: experimental
---

# SAP Treasury Cash Risk Review

## Purpose

Assess the control posture, configuration design, and governance quality of SAP Treasury and Risk Management (TRM) and SAP Cash Management implementations within S/4HANA. Evaluate cash position and liquidity forecasting controls by reviewing cash management configuration, memo record governance, bank statement processing automation (electronic bank statement / MultiCash / EBAM), liquidity item hierarchy design, and whether cash position reporting provides an accurate and timely view of available liquidity. Review bank account management (BAM) governance by assessing SAP Bank Account Management configuration: bank account master data governance, account opening and closing approval workflows, signatory management, bank account authorization controls, and whether unauthorized bank accounts can be created or modified without a four-eyes approval. Assess in-house cash (IHC) and payment factory design by evaluating in-house bank configuration, internal account structure, payment request routing controls, netting design, and whether the payment factory aggregation logic prevents unauthorized outbound payment aggregation. Evaluate hedge and exposure management controls by reviewing financial instrument configuration (OTC derivatives, bonds, interest rate instruments), treasury position management, exposure determination logic, hedge designation and documentation workflow (hedge accounting under IFRS 9 / IAS 39), ineffectiveness calculation, and whether hedge documentation gaps create audit or accounting risk. Assess payment processing fraud controls by reviewing dual-control configuration in payment approval (payment request status management, payment release authorization, bank communication management channel controls), SWIFT or host-to-bank connectivity governance, and whether a single user can initiate, approve, and release a payment to an external bank without a second authorized approver. Review segregation of duties across treasury operations by identifying combined authorization over cash position manipulation, payment release, bank account management, and financial instrument trading. Does not connect to or mutate any live SAP S/4HANA Treasury, banking, or trading system. Never executes payments, trades, hedges, settlements, or bank transfers.

## When to use

Use this skill when the user asks to:

- review SAP S/4HANA Cash Management configuration: cash position structure, liquidity item hierarchy design, memo record governance, bank statement processing (electronic bank statement / BAI2 / MT940 / CAMT), cash concentration and zero-balancing configuration, and whether cash position reporting provides timely and complete visibility over the group's cash,
- assess SAP Bank Account Management (BAM) governance: bank account master data management, account lifecycle workflow (open, modify, close), signatory management and authority matrix, bank account authorization objects, four-eyes approval configuration for account creation and modification, and whether unauthorized bank accounts can be established or altered without a documented approval chain,
- evaluate SAP in-house cash (IHC) configuration and payment factory design: in-house bank structure, internal account assignment, payment request routing logic, netting and settlement controls, payment factory aggregation governance, and whether the in-house cash configuration allows internal payment requests to be aggregated and released externally without dual-control authorization,

## When not to use

- When the user needs live inspection of cash positions, bank account balances, outstanding payment runs, or financial instrument positions — this skill accepts only user-provided configuration summaries, authorization object exports, bank account master data reports, hedge documentation summaries, payment run logs, or written descriptions of the treasury landscape.
- When the request is about SAP S/4HANA Finance Accounts Payable (FI-AP) payment run configuration (F110) without a treasury dual-control or fraud control angle — use `sap-finance-fico-controls-review` for FI-AP payment run controls in the FI context.
- When the request concerns SAP Ariba supplier payments or procurement-driven payment processing without a treasury management system angle — use `sap-procurement-ariba-value-leakage-review` for procurement payment controls.
- When the request is specifically about SAP GRC Access Control ruleset design for TRM transaction codes — use `sap-security-iam-grc-sod-review` for GRC ruleset assessment; this skill identifies treasury SoD exposures in process terms rather than reviewing the GRC system itself.
- When the request concerns SAP Analytics Cloud or SAP Datasphere treasury dashboards rather than the underlying TRM/Cash Management control configuration — visual analytics design is out of scope for this skill.

## Does not touch live systems

This skill operates on user-provided configuration descriptions, bank account master data reports, authorization object exports, payment run logs, hedge documentation summaries, in-house cash structure descriptions, bank statement processing configuration notes, financial instrument setup descriptions, or written descriptions of the treasury and cash management landscape. It does not connect to any SAP S/4HANA Treasury system, SAP Bank Communication Manager, SWIFT network, banking portal, Fiori launchpad, SAP GUI session, or backend RFC. It does not initiate, approve, release, cancel, or modify any payment, bank transfer, trade, hedge, settlement, or financial instrument transaction.

**This skill never executes payments, trades, or hedges.** No payment run initiation, no payment release, no bank transfer, no FX trade execution, no hedge designation or de-designation, no financial instrument creation or settlement, and no bank account opening or closing is performed or recommended as a direct action in this skill's execution path. All remediation recommendations describe configuration, authorization, or process design changes to be implemented and tested in a non-production environment.

## Operating rules digest

- Classify treasury control findings before recommending. Every finding must be assigned to a treasury control domain (cash position and liquidity / bank account management / in-house cash and payment factory / financial instruments / hedge and exposure management / payment fraud controls / treasury SoD) before a remediation path is proposed.
- Single-user payment release authority is a first-order fraud risk. Any configuration allowing one user to create, approve, and release a payment to an external bank account without a second authorized approver is a `critical` finding. Escalate before other remediation.

## Live-environment rules

**This skill does not touch live systems.** There is no SAP S/4HANA RFC call, Fiori OData API invocation, SAP GUI session, BAPI execution, SWIFT network connection, banking portal access, or direct database query in this skill's execution path. Users must supply configuration summaries, authorization object exports, bank account reports, payment run logs, hedge documentation notes, or written descriptions of their treasury and cash management landscape for this skill to review.

**This skill never executes payments, trades, or hedges.** Recommendations describing remediation always apply to configuration, authorization, or process design — not to direct payment execution, trade entry, hedge designation, bank account creation, or financial instrument settlement.

## References

Load only when needed:

- [Workflow and output contract](references/workflow-and-output.md) — treasury control finding taxonomy, severity assignment, output format.
- [Safety checklist](references/safety-checklist.md) — non-negotiables, common treasury control review mistakes, when to push back.
- [Official sources](references/official-sources.md) — SAP S/4HANA Treasury and Risk Management, Cash Management, Bank Account Management, and payment fraud control documentation.
- [Operating rules](references/operating-rules.md) — Load when classifying findings and assigning severity.
- [Evidence rules](references/evidence-rules.md) — Load when labelling any claim.
- [Full trigger list](references/trigger-catalog.md) — Load when the request may fit beyond the triggers above.

## Response minimum (digest)

Return, at minimum:

- **Problem classification**: treasury control domain(s) affected (cash position and liquidity / bank account management / in-house cash and payment factory / financial instruments / hedge and exposure management / payment fraud controls / treasury SoD) and specific finding(s) per domain.
- **Refusal / escalation triggers**: if single-user external payment release authority or unauthorized bank account creation path is found, escalate to the treasury, audit, and GRC team before any further payments are processed or bank accounts are modified. If a finding requires live SAP Treasury system inspection, state that clearly and ask the user to supply the relevant export or description. This skill never executes payments, trades, or hedges under any circumstances.

Full list: [Response minimum](references/response-minimum.md) — Load when composing the final response.
