# Response Contract

Load when: composing the final review response.

Return, at minimum:

- the guard(s), redirect flow(s), dynamic link binding(s), route table, and/or `v-html`/
  `innerHTML` sink(s) in scope,
- ranked findings with file:line evidence, defect category
  (`client-guard-as-sole-authz` / `open-redirect` / `scheme-injection` / `reflected-xss` /
  `redirect-loop` / `catch-all-misconfig` / `history-mode-server-misconfig`), the concrete
  data-flow trace (the guard-to-endpoint gap, or the full origin-to-sink path naming every hop),
  and a fix sketch matching Vue Router's documented pattern,
- for every guard finding, an explicit statement of whether server-side enforcement evidence was
  found and where — never infer it exists without evidence on the traced path,
- evidence level per finding (`repo evidence`, `documentation-based`, or `inference`), with
  structural-risk findings explicitly labeled as structural risk, not confirmed-exploited,
- verdict (approve / approve-with-notes / block),
- open questions or scope the review could not cover (e.g., "confirming the API layer actually
  rejects unauthorized requests requires a live request or reading server-side code outside this
  diff's scope").
