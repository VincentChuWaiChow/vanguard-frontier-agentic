# Context7 Documentation Protocol

Load when: making version-sensitive library or API claims, or when Context7 is unavailable.

- Resolve and query `/websites/nuxt_4_x` (primary; Nuxt 4 prose docs) and
  `/websites/nuxt_3_x` (Nuxt 3 prose docs) before citing any `runtimeConfig`,
  `useState`, `$fetch`/`event.$fetch`/`useRequestFetch`/`useRequestHeaders`,
  payload/`devalue`, `routeRules`, or `useResponseHeader` behavior as fact. Both are
  Nuxt's own documentation site content mirrored into Context7 — treat matches from
  either as `documentation-based`.
- Confirm which Nuxt major the target repo uses (`package.json`'s `nuxt` dependency)
  before assuming version-specific defaults; the APIs this skill covers are stable
  across 3/4, but state which major was confirmed when citing a claim.
- The third-party `nuxt-security` module's exact default header set and
  configuration surface is **not** covered by Nuxt's own Context7-indexed docs —
  never state a specific default for it as `documentation-based`. Confirm its
  presence/config by reading the repo's `nuxt.config.ts` directly, and label any
  claim about its behavior `inference` unless corroborated by the module's own
  documentation (not currently in scope for this skill's Context7 grounding).
- Do not invent API names. If Context7 does not confirm an API or default, say so
  explicitly and label the claim `inference`.
- If Context7 is unavailable, fall back to the `official_docs` URLs in this skill's
  `metadata.json` and label the claim `documentation-based, unverified against
  current release`.
