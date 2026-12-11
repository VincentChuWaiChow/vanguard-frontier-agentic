# Trigger Catalog

Load when: deciding whether a request is in scope or which sibling skill applies.

Use this skill when the user asks to:

- review a `router.beforeEach`/`beforeEnter` guard (or a Nuxt `definePageMeta`/route-middleware
  equivalent) that gates access to a route,
- audit a login/logout flow's post-authentication redirect handling,
- assess whether a `<router-link :to="...">` or dynamic `:href` binding is safe from scheme
  injection,
- investigate whether `route.params`/`route.query` reaching a `v-html` or `.innerHTML` sink is
  exploitable,
- review a route table for redirect-loop risk, catch-all overreach, or `history`-mode
  server-fallback exposure,
- perform a pre-launch security review of a Vue Router-based application's navigation layer.

Do not use this skill for:

- general route-tree structure, loader/code-splitting, or focus-management review with no
  security angle — use `routing-navigation-review` instead (and note it targets React
  Router/Next.js, not Vue Router),
- Pinia/Vuex store security (persisted sensitive data, SSR store-singleton pollution, untrusted
  hydration payloads, client-held role flags as an authorization source) — use
  `vue-state-store-security-review` instead,
- SSR entry-point cross-request state pollution or general `v-html`/dynamic-URL injection
  unrelated to router data — use `vue-ssr-security-review` instead; this skill's injection scope
  is specifically `route.params`/`route.query` reaching a sink, not every `v-html` in the app,
- broad token-storage, cookie-flag, CSRF, or OAuth/OIDC flow review with no router-specific
  mechanism in play — use `frontend-auth-session-security-review` instead; this skill covers
  only the router-mediated open-redirect mechanism (`route.query.redirect`/`returnUrl`), not
  session/token architecture generally,
- confirming a bypass has already been exploited in production (concurrent-request reproduction,
  live penetration testing, a captured attack) — static analysis proves the structural risk, not
  that it has already been exploited.

## Context7 Documentation Protocol

- Resolve the Vue Router library ID with `resolve-library-id` (matched result: `/vuejs/router`,
  Vue Router's own source-and-docs repository) before citing any guard-mechanism, redirect-API,
  or dynamic-matching claim.
- Use `query-docs` against `/vuejs/router` to corroborate: navigation-guard return semantics
  (`beforeEach`/`beforeEnter` returning `false`/a location/`undefined`, and the legacy `next`
  argument's call-exactly-once contract), the documented `to.name !== 'Login'` self-exclusion
  pattern, redirect function shapes (`redirect: to => ({ path, query })`), `route.params`/
  `route.query` exposure with no built-in escaping, `router.push`'s acceptance of bare string
  paths, `createWebHistory()`'s server-fallback requirement, and the `/:pathMatch(.*)*`
  catch-all pattern. These are all `repo evidence` claims — cite the specific guide file
  (navigation-guards, redirect-and-alias, dynamic-matching, history-mode) alongside the claim.
- The conclusion that a client-side guard must not be the *sole* authorization boundary is not
  itself a Vue-Router API fact — Vue Router's docs describe guards strictly as navigation
  control flow (cancel/redirect/proceed), never as an access-control mechanism. Label this
  specific conclusion `inference`, grounded in general server-side-enforcement security practice
  (`documentation-based` via OWASP), layered on the `repo evidence` fact that guards are
  browser-executed callbacks.
- The claim that `v-html` bypasses Vue's default template auto-escaping is general Vue
  template-compiler behavior, not a Vue-Router API — ground it in the Vue security guide
  (`documentation-based`, listed in this skill's `official_docs`), not in `/vuejs/router`.
- Read `package.json` first to confirm the Vue Router major version in use — guard signatures
  (return-value guards vs. the legacy `next` third argument), redirect object shape, and
  catch-all syntax (`/:pathMatch(.*)*` in v4 vs. legacy `*` in v3) differ across majors; do not
  apply v4 API names to a v3 codebase or vice versa.
- If Context7 is unavailable, fall back to the `official_docs` URLs in this skill's
  `metadata.json` and label the claim `documentation-based, unverified against current release`.
