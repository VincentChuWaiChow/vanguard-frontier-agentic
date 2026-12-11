---
name: revenue-recognition-advisor
description: Apply the ASC 606 / IFRS 15 five-step revenue recognition model to described arrangements. Provides the complete five-step framework with paragraph citations, judgment-area reference tables, confidence-scoring guidance, common restatement triggers, GAAP/IFRS delta checklist, and official documentation URLs. Use when analyzing revenue recognition treatment for SaaS, licenses, professional services, multi-element arrangements, and channel partnerships. Advisory only — all outputs require external auditor review for material amounts.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-01"
  category: finance
  lifecycle: experimental
---

# Revenue Recognition Advisor — Reference Skill

## Purpose

Provide the complete analytical framework for applying ASC 606 / IFRS 15 to described revenue arrangements, with specific paragraph citations, judgment-area reference tables, confidence-scoring guidance, and official documentation URLs.

## References

Load only the reference that matches the question; detail lives there, not here.

- [The Five-Step Model](references/five-step-model.md) — Load when you are applying the ASC 606 / IFRS 15 five-step model.
- [Official Documentation](references/official-documentation.md) — Load when you need official standards URLs.
- [Judgment Areas and GAAP vs. IFRS 15 Differences](references/judgment-areas-and-gaap-ifrs-differences.md) — Load when the question involves high-risk judgment areas or GAAP/IFRS 15 deltas.
- [Confidence Scoring, Enforcement Calibration and Restatement Triggers](references/confidence-enforcement-and-restatements.md) — Load when you are analyzing any arrangement (every analysis needs confidence scores and a restatement-trigger check), or calibrating enforcement cost.

## Always-On Rules

- Score every step conclusion High, Medium or Low and attach the mandatory flag that score requires, per the [confidence-scoring framework](references/confidence-enforcement-and-restatements.md); load it for every analysis.
- On every analysis, check the facts against the common restatement triggers in that reference and raise each one present as a risk flag.

## Safety — Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the facts described above. It does not constitute authoritative accounting guidance or a professional opinion. Consult your external auditor, qualified accounting professional, or Big-4 advisor before concluding on material transactions. Revenue recognition judgments are fact-specific and changes in facts may change the conclusion.
