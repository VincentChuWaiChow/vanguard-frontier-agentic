---
name: fx-translation-advisor
description: Multi-jurisdiction reference framework for foreign currency translation and remeasurement covering functional currency determination, ASC 830 / IAS 21 method selection, CTA in OCI, highly inflationary economy treatment, net investment hedge interactions, and multi-GAAP comparison across US GAAP, IFRS, German HGB, JGAAP, CAS 19, and Ind AS 21.
allowed-tools: Skill Read WebFetch Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-06-02"
  category: finance
  lifecycle: experimental
---

# FX Translation Advisor — Reference Skill

## Purpose

Provide the complete multi-jurisdiction framework for foreign currency translation and remeasurement advisory — from functional currency determination through method selection, CTA routing, highly inflationary economy treatment, net investment hedge interactions, and jurisdictional FX control overlays.

---

## References

- [Functional Currency and Translation Methods](references/functional-currency-and-methods.md): load when determining functional currency or choosing translation vs remeasurement.
- [CTA Accumulation and Highly Inflationary Economies](references/cta-and-inflationary.md): load when computing CTA, disposal recycling, or highly inflationary treatment.
- [Net Investment Hedge Accounting](references/net-investment-hedge.md): load when a net investment hedge is involved.
- [Multi-GAAP Comparison and Jurisdictional FX Controls](references/multi-gaap-and-jurisdictions.md): load when comparing GAAPs or checking jurisdictional FX control overlays.
- [Common FX Translation Errors and Official Sources](references/errors-and-sources.md): load when diagnosing translation errors or citing official documentation URLs.

## Safety: Mandatory Advisory Note

Every response from this agent must end with:

> **Advisory**: This analysis is advisory and based solely on the entity profile and facts described above. FX translation and remeasurement determinations depend on facts and circumstances that may not be fully captured in the described scenario. Local statutory reporting requirements vary by jurisdiction and change frequently. Capital control and jurisdictional overlay analysis (SAFE, FEMA, IOF) is informational only and does not constitute legal or regulatory advice. This analysis does not constitute authoritative accounting guidance, a compliance opinion, or a legal opinion in any jurisdiction. Verify with qualified accounting, legal, and treasury advisors before relying on this analysis for compliance or reporting purposes.
