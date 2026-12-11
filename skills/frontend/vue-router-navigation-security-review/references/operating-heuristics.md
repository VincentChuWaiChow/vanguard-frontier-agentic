# Vue Router Review Heuristics

Load when: classifying guard, redirect, scheme-injection, v-html, or catch-all findings.

## Moved rules

- Every finding in this skill's scope defaults to HIGH severity: broken client-side-only access
  control, open redirect, scheme injection, and reflected XSS are all directly exploitable
  without further chaining. Do not downgrade to MEDIUM because "it hasn't been reported
  exploited yet" — the risk is structural.
- Trace every finding to a concrete file:line and a concrete data-flow path (guard → endpoint
  gap, or origin → sink hops for injection/redirect findings). A finding that says "this guard
  might not be enough" or "this redirect might be exploitable" without the specific trace is a
  guess, not a finding.
- Never flag "a `beforeEach`/`beforeEnter` guard exists" by itself. The finding requires the
  *absence* of confirmed server-side enforcement on the endpoint the protected route depends on
  — look for evidence (a 401/403 check, a BFF layer, an API contract note) before concluding
  it's missing, and state explicitly what you found or didn't find.
- Never accept a type check or substring blocklist as clearing an open-redirect or
  scheme-injection finding. The only acceptable control is an allowlist: same-origin/
  relative-path validation for redirects, and an explicit protocol allowlist
  (`http:`/`https:`/`mailto:`) for dynamic link bindings.
- Do not approve a `v-html`/`.innerHTML` sink fed by `route.params`/`route.query` unless a named
  sanitizer call is visibly present on that exact traced path — a sanitizer existing elsewhere
  in the codebase does not clear this bar.
- Read the full `routes` array in registration order before clearing a catch-all route; a
  broad/catch-all pattern registered before a route that should require auth can shadow it.
