# Trigger Catalog

Load when: deciding whether a request is in scope or which sibling skill applies.

Use this skill when the user asks to:

- review a Nuxt `nuxt.config.ts` `runtimeConfig`/`routeRules` block for
  secret-exposure or missing-header risk,
- review a `server/api/*` or `server/routes/*` handler that calls out to another
  service (`$fetch`/`ofetch`/`event.$fetch`),
- investigate a report of one user seeing another user's data from a Nuxt app — the
  classic cross-request state pollution symptom,
- assess whether a `useState`/payload value rendered with `v-html` is safe,
- perform a pre-launch security review of a Nuxt 3/4 full-stack application.

Do not use this skill for:

- a Nuxt app's client-only component architecture, composable-extraction quality, or
  reactivity-boundary design with no security angle — use
  `vue-composition-api-architecture-review` instead,
- general Vue SSR concerns (non-Nuxt `entry-server.js`, raw `@vue/server-renderer`
  usage) with no Nuxt-specific API involved — use `vue-ssr-security-review` instead,
- Vuex/Pinia store internals or Vue Router navigation-guard security with no
  Nuxt-specific `runtimeConfig`/`server/`/`useState` surface — use
  `vue-state-store-security-review` or `vue-router-navigation-security-review`
  instead,
- a bug that requires live traffic reproduction (concurrent-request load testing, a
  captured cross-user response, an actual SSRF probe against a running deployment) to
  confirm exploitation — static analysis proves the structural risk, not that it has
  already been exploited in production.

## Context7 Documentation Protocol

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
