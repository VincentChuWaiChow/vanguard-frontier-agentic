# Evaluation contract

## Level
Targeted, with evidence levels kept apart:

1. Static integrity: regenerated files match data; references, ledgers and links resolve.
2. Routing: native grader on hand-authored expectations.
3. Executable semantics: a deterministic Python model of the retry protocol, with mutants
   that must be killed. It proves properties of its model only, not of any Rust service.
4. Model behaviour: not run (no authorized harness). Cases stay `not-run`.
5. Business value: not run. No baseline reviewer comparison exists.

## Acceptance
- Gap demonstrated on the current tree (quoted path:line), not inferred from the prompt.
- Red check before the change, green after, plus a negative probe or mutant.
- Owning gates and the full suite pass.

## Rejection
- A change whose only justification is the prompt's suggestion, with no observed gap.
- A citation that requires widening `tests/validate-skill-references.py` allowlists.
- Any new role without evidenced recurring failure and a distinguishing oracle.

## Publication gate
The supplied prompt says "Never push" and "Do not sign, commit or open a PR without
authorization". CLAUDE.md's Definition of done says work is finished only when pushed. The
user's current request outranks the repository default, so this run stops before commit
and asks. The container is ephemeral: uncommitted work is lost if the session ends.
