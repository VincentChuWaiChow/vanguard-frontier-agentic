# Eval Definition: skill-content-regression

Regression eval for any change that rewrites or splits `SKILL.md` files (for
example the HR-SIZE 70-line burn-down). Workflow from
`.claude/skills/eval-harness/SKILL.md`; grader in `skill_content_regression.py`.

## Regression evals (code grader, deterministic)

Run against every skill under `skills/` or `.claude/skills/` with any changed
file (SKILL.md or a reference) that exists in both refs. The grader reads only
git objects, `expected-deltas.json` included (from HEAD), never the working tree:

1. E1 size: SKILL.md is at most 70 lines.
2. E2 frontmatter: byte-identical to the base.
3. E3 body: every non-heading base body line is in SKILL.md or its `references/`.
4. E4 references: every line of a pre-existing reference file is kept.
5. E5 links: every relative link in SKILL.md resolves inside the skill.
6. E6 safety: a base safety-like heading leaves one in SKILL.md (HR-SAFE).
7. E7 blocks: wrapped paragraphs and bullets stay contiguous in one file.

Intentional deltas go in `.claude/evals/expected-deltas.json` (`{"<skill dir>":
[{"line", "reason"}]}`), committed at HEAD; such a skill reports DELTA, never
PASS. A deleted skill fails unless approved there with `{"skill_deleted": true,
"reason"}`; an added skill is reported but not graded. Exit 1 on a failure, 2
when nothing is applicable, else 0.

## Success metrics

- pass^1 = 100% of graded skills; the grader reads only git objects, so
  pass^3 is checked by three byte-identical runs.

## Run

```bash
python3 .claude/evals/skill_content_regression.py            # merge-base of origin/master..HEAD
python3 .claude/evals/skill_content_regression.py BASE HEAD  # explicit refs
```

## Known limits

- Line membership, not meaning: a line moved to an unrelated reference, or a
  generic line also present elsewhere, still passes E3.
- New or reworded lines are not graded; review them in the diff.
- No model-based grader: it does not test whether a skill still triggers or
  behaves the same in a harness.
- 315/315 is line preservation, not semantic equivalence and not a security
  review. `npm run validate:eval-tooling` runs its own RED/GREEN tests.
