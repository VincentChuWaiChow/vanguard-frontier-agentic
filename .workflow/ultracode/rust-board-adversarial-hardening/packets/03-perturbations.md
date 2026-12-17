# Packet 03: Perturbation coverage

## Objective

Find perturbation pairs where a reference covers a distinction but no eval case tests one
side of it.

## Ownership (read-only)

Sonnet read-only agent. No file edits.

## Do

- List each paired distinction in the references. Check both sides for a case.
- Report one-sided pairs with the reference `path:line` and the nearest case.
- Check maestro cases for a README-approval injection carrier and a pure-CSS exit carrier.

## Do not

- Do not write cases.
- Do not claim a case passes. All cases are `not-run`.
- Do not edit.

## Expected output

A list of one-sided pairs and the nearest existing case for each.

## Handoff format

Summary, evidence, decisions, risks, checks run, open questions.
