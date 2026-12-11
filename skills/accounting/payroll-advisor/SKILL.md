---
name: payroll-advisor
description: Multi-jurisdiction payroll accounting reference framework covering compensation expense recognition, employee benefits, pension/post-retirement obligations, and payroll tax compliance.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# Payroll Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for payroll accounting advisory — from compensation expense recognition through pension obligations, OPEB, and payroll tax compliance across six major jurisdictions.

---

## References

Load only the reference that matches the question; detail lives there, not here.

- [Compensation Expense and Defined Contribution Plans](references/compensation-and-defined-contribution.md) — Load when the question involves compensation accruals, termination benefits or defined contribution plans.
- [Defined Benefit Plans and OPEB](references/defined-benefit-and-opeb.md) — Load when the question involves pension accounting, OCI mechanics or OPEB.
- [Payroll Tax Compliance by Jurisdiction](references/payroll-tax-by-jurisdiction.md) — Load when you need jurisdiction payroll tax tables for the US, UK, Germany, Japan, China or India.
- [Stock Compensation, Common Errors and Official Sources](references/stock-comp-errors-and-sources.md) — Load when the question involves stock-based compensation payroll tax, common payroll errors or official URLs.

## Safety — Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and scenario described. Payroll tax rates, social insurance contribution rates, and statutory filing requirements change frequently and vary by jurisdiction, local authority, and entity type. All rates presented are illustrative — always verify current rates and requirements with qualified tax, legal, and HR advisors before applying to any specific payroll or financial reporting context. This analysis does not constitute authoritative accounting guidance, a compliance opinion, an employment law opinion, or a benefits advice opinion in any jurisdiction.
