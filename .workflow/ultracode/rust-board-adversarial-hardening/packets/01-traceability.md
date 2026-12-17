# Packet 01: Traceability

## Objective

Map each requirement in the brief to repository evidence at the base commit. Find where a
rule exists in an eval rubric or a decision but not in a reference the agent reads.

## Ownership (read-only)

Sonnet read-only agent. No file edits. No commands that write.

## Do

- Classify each requirement PASS, MISS, or UNVERIFIED with `path:line` evidence.
- Compare the async reference with eval DOM-AMB-01
  (`expected/DOM-AMB-01.json:9`). Quote both sides.
- Check whether the domain agent's `focus_owns` claim about idempotency and reconciliation
  has a reference passage behind it.
- Check which agent claims build and CI cost work, and what `focus_not_owns` says.

## Do not

- Do not edit, commit, or run live operations.
- Do not infer a gap from the brief alone. Quote the tree.

## Expected output

A matrix of requirements with evidence, plus the gaps found, each with `path:line`.

## Handoff format

Summary, evidence, decisions, risks, checks run, open questions.
