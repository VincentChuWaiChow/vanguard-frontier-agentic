# Context7 Documentation Protocol

Load when: making version-sensitive library or API claims, or when Context7 is unavailable.

Before making any claim about ICU MessageFormat syntax, `Intl` API behavior, or a
specific i18n library's plural/formatting API, ground it via Context7:

1. Call `resolve-library-id` for the library in scope (e.g., `formatjs`, `next-intl`,
   `react-intl`, `i18next`) or the runtime spec area (`ECMA-402`/`Intl`).
2. Call `query-docs` for the specific syntax or API behavior before citing it (plural
   category names, `selectordinal` syntax, `Intl.PluralRules` options, locale-matching
   behavior).
3. Prefer official docs (FormatJS docs, TC39 ECMA-402 spec, MDN `Intl`, Unicode CLDR)
   over memory — plural rule sets and `Intl` option names are locale- and
   spec-version-sensitive.
4. If Context7 has no coverage for a library in scope, fall back to the official docs
   listed below and mark the claim `documentation-based (uncertain — no Context7
   coverage)`.
5. Never invent ICU syntax, `Intl` constructor options, or CLDR plural-category names.
   Verified from Context7 (FormatJS docs) for this skill: the canonical CLDR plural
   categories are `zero`, `one`, `two`, `few`, `many`, `other` (not every language uses
   every category — e.g. English uses only `one`/`other`; Arabic uses all six), and ICU
   MessageFormat also supports exact-value matches via `=N` (e.g. `=0 {No items}`)
   layered alongside category matches.
