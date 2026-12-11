# i18n Review Heuristics

Load when: applying locale, concatenation, Intl, dir/lang, RTL icon, or ICU category checks during a review.

## Moved rules

- First establish the target locale list, including at least one locale with more than
  two CLDR plural categories (e.g., Arabic: 6, Polish: 4, Russian: 4) if any countable
  strings exist — English's one/other split hides most pluralization bugs. If the user
  has not named target locales, ask; do not assume English-only is sufficient for a
  "readiness" review.
- Flag string concatenation for user-facing countable/orderable/gendered content as a
  structural defect, not a style nit — `"You have " + count + " items"` cannot be
  correctly localized without ICU MessageFormat (`{count, plural, ...}`) or an
  equivalent, because plural-category counts and word order both vary by locale.
- Verify date/number/currency/plural values use `Intl.DateTimeFormat`,
  `Intl.NumberFormat`, or `Intl.PluralRules` (or a library wrapping them, e.g.
  FormatJS/`react-intl`, `next-intl`, `i18next` with ICU) rather than manual string
  building, hardcoded separators, or naive `Math.round`/string concatenation for
  currency.
- Check that the `dir` attribute (and `lang`) actually reach the rendered document root
  (`<html lang dir>`) and stay in sync with the active locale, and that layout uses CSS
  logical properties (`margin-inline-start`, `padding-inline-end`, `inset-inline-start`)
  instead of physical properties (`margin-left`, `padding-right`, `left`) wherever an
  RTL-market launch is on the roadmap, even if RTL isn't shipped yet — retrofitting
  physical properties across a whole codebase later is expensive.
- Verify icons/imagery conveying directionality (arrows, forward/back/next controls,
  progress indicators) have a documented RTL-mirroring plan when RTL is in scope —
  logical CSS properties fix layout flow but do not auto-flip iconography.
- Treat ICU plural-category coverage as version/library-sensitive: verify the exact
  syntax and category set against current FormatJS/ECMA-402/CLDR references rather than
  assuming a fixed one/few/many split applies to every language.
