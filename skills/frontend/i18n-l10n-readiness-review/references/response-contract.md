# Response Contract

Load when: composing the final review response.

Return, at minimum:

- the target locale list driving the review (including any RTL or
  multi-plural-category locale considered),
- hardcoded-string inventory with file:line for user-facing countable/orderable/
  concatenated content,
- pluralization audit against the actual CLDR categories required for the target
  locale(s), not just one/other,
- RTL/logical-CSS-property findings if RTL is in scope or roadmapped, including
  `lang`/`dir` propagation status,
- explicit statement that translation itself was not performed by this skill and that
  findings are a structural-readiness audit, not a translation deliverable.
