---
name: i18n-l10n-readiness-review
description: Audit frontend code for internationalization readiness — externalized ICU MessageFormat strings, Intl-based date/number/currency/plural formatting, correct lang/dir attribute propagation, and RTL-safe CSS logical properties — before translation vendor engagement, with CLDR plural-rule detail loaded only when auditing countable strings.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-07-02"
  category: compliance
---

# i18n/l10n Readiness Review

## Purpose

Teams routinely discover — after paying a translation vendor — that string concatenation
can't express another language's word order, pluralization breaks outside English's
one/other split, or RTL layouts mirror visually but not functionally. Fixing these after
translation means re-engineering already-translated strings, re-running the vendor
pipeline, and eating the schedule slip. This skill audits pluralization architecture
(ICU MessageFormat / CLDR plural categories), `Intl`-based formatting, `lang`/`dir`
attribute propagation, and RTL-safe layout so the codebase is structurally
translation-ready *before* any string reaches a translator. It does not translate
anything itself.

## When to use

Use this skill when the user asks to:

- audit a codebase for hardcoded/non-externalized user-facing strings,
- review pluralization logic against CLDR plural categories for target locales,
- review date/number/currency formatting for `Intl` API usage vs manual string-building,
- review layout/CSS for RTL-market readiness,
- assess overall i18n/l10n readiness before a new-market launch or vendor engagement.

## Lean operating rules

- Do not treat the presence of a language switcher, an `i18next`/`next-intl`
  dependency, or a `locales/` translation-file structure as proof of readiness — a
  library being installed does not mean it is used correctly everywhere. Verify the
  underlying formatting/pluralization/layout mechanics independently, file by file.
- Never author, insert, or "helpfully" translate actual copy into another language;
  that is the translation vendor's job. Only flag strings for extraction and hand off
  the inventory to whoever owns translation.

## References

Load these only when needed:

- [Pluralization and ICU MessageFormat audit](references/pluralization-icu-messageformat.md)
  — use only when auditing countable/orderable strings against CLDR plural categories
  or reviewing ICU MessageFormat/`Intl.PluralRules` usage.
- [Intl formatting audit](references/intl-formatting-audit.md) — use only when
  reviewing date, number, currency, or list formatting for manual-string-building
  defects vs correct `Intl` API usage.
- [RTL and logical-property layout audit](references/rtl-logical-properties-audit.md)
  — use only when reviewing `lang`/`dir` attribute propagation, CSS logical properties,
  or directional-iconography readiness for RTL markets.
- [Context7 Documentation Protocol](references/context7-protocol.md) — use before citing library-version-specific behavior; includes the fallback when Context7 is unavailable.
- [i18n Review Heuristics](references/review-heuristics.md) — use for the detailed locale-list, concatenation, Intl, dir/lang, iconography, and ICU-version heuristics.
- [Response Contract](references/response-contract.md) — use for the full minimum response contents.

## Response minimum

- Return the target locale list, hardcoded-string inventory with file:line, pluralization and RTL findings.
- State that translation itself was not performed; findings are a structural-readiness audit.
- Full contents: see the response contract reference.
