# Packet 05: Refuter 1

## Objective

Attack changes C1 to C5 as an independent reviewer. Try to show each is wrong, too weak,
or unproven.

## Ownership (read-only)

Opus read-only agent. No file edits.

## Do

- Read the diff, the new reference, the model, the new cases, and the routing fixtures.
- For the model, look for mutants that survive and properties it cannot show.
- For the reference, check each unconditional claim for a missing condition.
- Report each finding with `path:line`, severity, and a suggested fix.

## Do not

- Do not edit.
- Do not accept the author's own labels as evidence.

## Expected output

A numbered finding list. This packet returned 10 findings, F1 to F10.

## Handoff format

Summary, evidence, decisions, risks, checks run, open questions.
