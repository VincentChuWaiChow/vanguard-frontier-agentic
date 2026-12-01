# Packet 02: Shared process contract review

## Objective
Challenge the test-only extraction, same-oracle cross-lock execution and controlled child lifetime.

## Sources
TUI tests/process_contracts.rs and support/process_cases.rs; unchanged controlled process_helper.rs; Desktop tests/process_contracts.rs; scoped task/eval and structured results.

## Ownership
Read-only by contract; parent owns edits, all helpers/Cargo and Git.

## Do
Check unchanged existing assertions/names, explicit roots, independent argv expectations, finite output/deadline assumptions, kill plus actual wait, guards and limits. Flag concrete source/evidence blockers with file:line and minimal repair.

## Do not
Edit, execute Cargo/helpers/displays/Docker/Git mutations, read credentials/env/raw logs, fan out or publish. Only finite snapshot/exit/streams use the new std driver; no general-drain, async executor, tree/cancel/OS ownership parity claim.

## Expected output
Five evidence fields, source locations and scoped risks. Parent settles final results and may apply one bounded review repair.

## Verification
Parent runs real contracts under each lock and feature mode plus isolated negative fixture mutants, regressions and staged secret checks.

## Handoff format
Verdict, evidence level, blockers, safe next actions, open questions.
