# Packet 06: Refuter 2

## Objective

Verify that the fixes for F1 to F10 hold, and look for new defects the fixes introduced.

## Ownership (read-only)

Opus read-only agent. No file edits.

## Do

- Check each finding against the current tree and report FIXED, PARTIAL, or OPEN.
- Re-run the mutant list against the model and confirm each is killed by its intended
  invariant.
- Look for regressions in routing fixtures 022 to 024 and in the new eval cases.

## Do not

- Do not edit.
- Do not repeat findings already dispositioned unless the fix fails.

## Expected output

A per-finding status and any new findings. Result: pending at the time of writing.

## Handoff format

Summary, evidence, decisions, risks, checks run, open questions.
