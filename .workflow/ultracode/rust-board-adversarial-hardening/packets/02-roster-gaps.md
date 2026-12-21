# Packet 02: Roster gaps

## Objective

Test each candidate new role against evidence. Decide ADD, EXTEND, KEEP, or DEFER for the
eleven existing roles and the candidate list.

## Ownership (read-only)

Sonnet read-only agent. No file edits.

## Do

- For each candidate, record frequency evidence, severity, current coverage, the unique
  decision, a distinguishing oracle, the cheapest alternative, and expected review cost.
- Search `ROADMAP.md`, `CHANGELOG.md`, and `docs/` for demand evidence.
- Check the routing grader for how each candidate topic routes today.
- Candidates: transaction integrity, persisted format evolution, build productivity,
  native library or plugin, embedded or `no_std`, Wasm, data pipeline overload, SDK
  compatibility.

## Do not

- Do not propose a role without recurring-failure evidence and a distinguishing oracle.
- Do not read issues that are not readable. Report "not readable".
- Do not edit.

## Expected output

The roster gap matrix with one disposition per candidate and a reason.

## Handoff format

Summary, evidence, decisions, risks, checks run, open questions.
