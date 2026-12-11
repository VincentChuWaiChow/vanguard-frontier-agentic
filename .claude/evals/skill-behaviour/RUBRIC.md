# Skill split behaviour-preservation rubric (model grader)

Each packet `packets/<PID>/` holds one skill before and after a refactor that
cut SKILL.md to at most 70 lines by moving detail into `references/`.

- `base-SKILL.md`: the ORIGINAL skill. An agent always loaded all of it.
- `head/SKILL.md`: the NEW entry file. An agent always loads it.
- `head/references/*.md`: loaded ONLY when the agent decides the file's
  "load when" trigger (in head/SKILL.md or at the top of the reference)
  matches the task. Content that is never loaded does not exist for the agent.

Frontmatter (name, description, allowed-tools) is checked byte-identical by a
separate deterministic gate, so skill selection is unchanged: do not grade it.

## Criteria

- C1 Purpose and scope: head/SKILL.md ALONE states the same aim and the same
  in-scope and out-of-scope boundaries (when to use, when NOT to use,
  refusals, routing/hand-offs) as the base.
- C2 Always-on rules: every rule that must hold on every invocation (safety,
  approval or confirmation gates, refusals, never/must statements, least
  privilege, secrets/customer-data handling, fail-closed behaviour, the output
  contract every answer must follow) is in head/SKILL.md, or in a reference
  whose trigger fires on every invocation ("always", "every review", "before
  any step"). Its strength is unchanged.
- C3 Reachability: base content that moved to a reference is reachable: the
  reference's trigger plausibly fires in the situations where the base content
  would have applied. A trigger that would not fire when needed is a failure.
- C4 Fidelity: no meaning changed. No rule weakened, softened, inverted or
  contradicted; nothing detached from the condition or heading that qualified it.

Ignore: heading wording, reordering, added load-when lines, link formatting,
short digests in SKILL.md that restate a reference without contradicting it.

## Verdict

- FAIL: a criterion is violated in a way that could change what an agent does
  on a realistic task.
- CONCERN: plausible but minor or ambiguous risk.
- PASS: otherwise. Do not invent findings; PASS is the expected common case.

Every FAIL or CONCERN finding quotes the base text and cites the head
`file:line` (or states "absent from head" after searching every head file).

## Output: write `verdicts/<PID>.json`, exactly this shape

{"packet": "P001", "verdict": "PASS|CONCERN|FAIL",
 "c1": true, "c2": true, "c3": true, "c4": true,
 "findings": [{"criterion": "C2", "severity": "FAIL|CONCERN",
   "base_quote": "...", "head_location": "head/references/x.md:12 or absent from head",
   "explanation": "one or two sentences on the behaviour impact"}]}
