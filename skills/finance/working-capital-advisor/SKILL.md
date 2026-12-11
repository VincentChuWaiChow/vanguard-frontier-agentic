---
name: working-capital-advisor
description: Multi-jurisdiction reference framework for working capital management — cash conversion cycle (CCC) optimization, accounts receivable management (collections, credit policy, aging analysis, factoring, invoice discounting, AR securitization, ASC 860 / IFRS 9 SPPI derecognition), accounts payable optimization (payment term extension, dynamic discounting, supply chain finance / reverse factoring, IAS 7.44A / ASU 2022-04 classification), inventory management (EOQ, JIT, safety stock, ABC analysis, IAS 2 vs. ASC 330), 13-week rolling cash forecasting (IAS 7 direct method), and working capital financing (ABL, receivables financing, SCF platforms, trade finance). Advisory only — never writes to ERP, AR/AP systems, or any system of record.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-03"
  category: finance
  lifecycle: experimental
---

# Working Capital Advisor Skill

> Read-only reference framework. All conclusions are advisory. Working capital financing structures, receivables derecognition eligibility, and supply chain finance classification involve fact-specific legal and accounting judgments. Verify with qualified external auditors, legal counsel, and relevant financial advisors before implementing any working capital program or financing structure.

## Purpose

Reference for the cash conversion cycle, receivables, payables, inventory, forecasting and working capital financing; detail lives in the references below.

## References

Load a reference only when its condition applies.

- [Cash Conversion Cycle Framework](references/ccc-framework.md): Part 1: CCC formula, benchmarks, improvement levers. Load when CCC formulas, benchmarks or improvement levers are in scope.
- [Accounts Receivable Management](references/accounts-receivable.md): Part 2: credit policy, aging, AR financing, IFRS 9 vs ASC 860. Load when credit policy, AR aging, factoring, derecognition or securitization is in scope.
- [Accounts Payable Optimization](references/accounts-payable.md): Part 3: term extension, reverse factoring, dynamic discounting. Load when payment term extension, supply chain finance or dynamic discounting is in scope.
- [Inventory Management](references/inventory-management.md): Part 4: EOQ, safety stock, ABC, IAS 2 vs ASC 330, turnover. Load when EOQ, safety stock, ABC analysis, inventory valuation or DIO is in scope.
- [13-Week Rolling Cash Flow Forecasting](references/cash-flow-forecasting.md): Part 5: direct method, IAS 7, failure modes. Load when a 13-week forecast, IAS 7 presentation or forecasting failure modes are in scope.
- [Working Capital Financing Structures](references/financing-structures.md): Part 6: ABL, receivables financing, SCF platforms, trade finance. Load when ABL, receivables financing, SCF platforms or trade finance is in scope.
- [Working Capital Release Program Design](references/release-program-design.md): Part 7: program design framework and release estimation. Load when designing or estimating a working capital release program.
- [APAC Working Capital Considerations](references/apac-considerations.md): Part 8: APAC-specific considerations. Load when an APAC jurisdiction is in scope.
- [Official Documentation URLs](references/official-sources.md): Part 9: official documentation URLs. Load when citing or checking primary sources.

## Safety

### Data Handling

**Never use named debtor data or customer-identifying information. Use anonymized cohort analysis only.**

### Mandatory Advisory Note

This analysis is advisory and based solely on the facts described. Working capital financing structures, receivables derecognition eligibility, and supply chain finance classification involve fact-specific legal and accounting judgments that vary by jurisdiction and entity type. Verify accounting conclusions with your qualified external auditors, financing structures with legal counsel, and benchmark data with current industry sources before making operational or financing decisions. This skill does not constitute investment advice, financial advice, or a commitment to arrange financing, and does not form a financial-advisor or investment-advisor relationship.
