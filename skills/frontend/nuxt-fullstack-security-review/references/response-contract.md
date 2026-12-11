# Response Contract

Load when: composing the final review response.

Return, at minimum:

- the `runtimeConfig`/`routeRules` blocks, module-scope declarations, server
  routes, and/or template bindings in scope,
- ranked findings with file:line evidence, defect category
  (`runtimeconfig-exposure` / `cross-request-state-pollution` / `ssrf` /
  `credential-forwarding` / `payload-xss` / `missing-security-headers`), the
  concrete data-flow trace, and a fix sketch matching Nuxt's documented pattern,
- for every `useState`/payload → render-sink finding, an explicit statement of
  whether a sanitizer call is present on the traced path — never approve on the
  assumption one exists elsewhere,
- evidence level per finding (`repo evidence`, `documentation-based`, or
  `inference`), with structural risk findings explicitly labeled as structural
  risk, not as confirmed-exploited,
- verdict (approve / approve-with-notes / block),
- open questions or scope the review could not cover (e.g., "confirming actual
  cross-request leakage requires concurrent-request load testing, not static
  review").
