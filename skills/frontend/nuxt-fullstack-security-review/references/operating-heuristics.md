# Nuxt Review Heuristics

Load when: classifying runtimeConfig keys, module-scope state, SSRF paths, header forwarding, v-html sinks, or response headers.

## Moved rules

- Every finding in this skill's five defect classes defaults to HIGH severity
  (missing-security-headers may be MEDIUM-to-HIGH depending on the app's actual
  surface — see `references/ssrf-payload-and-response-headers.md`, Part 3). Do not
  downgrade a structural `runtimeConfig` exposure, cross-request state leak, SSRF
  path, or payload-XSS trace to informational because it has not been observed
  exploited yet.
- Trace every finding to a concrete file:line and a concrete data-flow path. A
  finding that says "this might leak the secret" or "this fetch call could be
  SSRF" without showing the specific config key, the specific module-scope
  declaration and its reachability, or the specific origin-to-sink trace is a
  guess, not a finding.
- Classify every `runtimeConfig` key by its actual nesting (top-level = private,
  under `public` = client-exposed) — never by variable name alone. A key named
  `apiSecret` sitting inside `public` is exposed; a key named `baseUrl` sitting
  outside `public` is still private and not itself a finding.
- Classify every module-scope declaration on two axes before flagging it:
  mutability/reactivity (only `useState`/`ref`/`reactive`/mutable objects are at
  risk; immutable constants are not), and reachability from server-rendered code
  (a declaration no server-rendered path ever touches is not a finding in this
  scope).
- Do not clear a `$fetch`/`ofetch`/`event.$fetch` call in a server route as safe
  from SSRF just because it "looks like an API call" — trace the destination URL
  to its origin and confirm either a hardcoded host or an explicit allowlist check
  before the request fires.
- Do not clear a header-forwarding call (`event.$fetch`'s default forwarding,
  `useRequestHeaders(...)`, or manual header spreading) as safe just because
  Nuxt documents the mechanism — the mechanism existing is not the same as its
  use being scoped to only the headers actually needed and only trusted
  destinations.
- Do not approve a `useState`/payload value reaching a `v-html` binding unless a
  named sanitizer call is visibly present on that exact traced path — a sanitizer
  existing elsewhere in the codebase does not clear this bar.
- Do not report "no security headers" as cleared just because *a* mechanism
  exists somewhere in the config — confirm the `routeRules` glob (or module
  config) actually covers the routes in scope before crediting it.
