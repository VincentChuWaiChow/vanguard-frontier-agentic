# Refuter brief

A first-pass grader flagged the packet below under RUBRIC.md (read it first).
Your job is to try to REFUTE each finding with evidence, not to agree.

For each finding in `verdicts/<PID>.json`:

1. Read `packets/<PID>/base-SKILL.md` and every file under `packets/<PID>/head/`.
2. Decide:
   - CONFIRMED: the base content is really missing, weakened, contradicted or
     unreachable for an agent that loads head/SKILL.md and only the references
     whose trigger matches, AND that could change what the agent does on a
     realistic task. Quote both sides with file:line.
   - REFUTED: the content is present with the same force (quote where), or its
     reference trigger does fire when needed, or the difference cannot change
     behaviour. Quote the evidence.
3. Severity of a CONFIRMED finding: HIGH (safety, approval, refusal, scope or
   secrets behaviour changes), MEDIUM (a workflow step or output-contract item
   may be skipped), LOW (wording or emphasis only).
4. Propose the minimal fix for CONFIRMED findings (e.g. "move line X back into
   SKILL.md Safety section", "widen trigger of references/y.md to ...").

Write `refuted/<PID>.json`:

{"packet": "P001", "findings": [{"criterion": "C2", "decision": "CONFIRMED|REFUTED",
  "severity": "HIGH|MEDIUM|LOW|null", "evidence": "quotes with file:line",
  "fix": "... or null"}]}
