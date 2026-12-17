# Rust board adversarial hardening

## Goal
Execute the supplied "Rust Engineering Board | Adversarial system prompt" against this
checkout: find which expensive Rust failure the board can still let through, and close it
with the smallest change that a falsifiable check distinguishes.

## Success criteria
- Every substantive change records failure, evidence, decision owner, control, falsifier,
  validation, residual risk and rollback (`integration.md`).
- A red check exists before each change and turns green only because of it; a mutant or
  negative probe shows the check fails for the intended reason.
- Roster gap matrix with KEEP/EXTEND/MERGE/DEFER/ADD and the cheaper option considered.
- Structural, routing, executable-model and model-behaviour evidence reported separately;
  model-behaviour and business-value levels stay `not-run` unless actually run.

## Current context
- Checkout: `VincentChuWaiChow/vanguard-frontier-agentic`, branch
  `claude/busy-maxwell-ksnk54`, base `e43cd13bc70e043ae4a23beafe0cebe5d58ab00b`, clean.
- The prompt names a `Raishin/vanguard-frontier-agentic` repository. It is outside this
  session's GitHub scope; the package name `@raishin/vanguard-frontier-agentic` shows the
  two share this tree. No remote was rewritten.
- Baseline: `npm run validate:rust-board` exit 0, 28 tests.

## Constraints
- Board agents stay static-review; no grant widens. Generated files are regenerated, never
  hand-patched. Source allowlist is not broadened to admit a citation.
- No payment system, network service or production asset is contacted. Synthetic data only.
- The prompt forbids commit, push and PR without authorization; CLAUDE.md says finish means
  pushed. Conflict recorded in `eval-contract.md`; the user's current prompt wins.

## Risk level
Medium: shipped skill content and eval fixtures for a public catalog; no runtime code path.

## Mode
Delegated. Four read-only packets in one wave (traceability, roster gaps, perturbation
coverage, Context7 research). The parent owns every edit, regeneration and verification.

## Work packets
1. `01-traceability` — id-to-artifact map, stale entries, pilot coverage.
2. `02-roster-gaps` — evidence per roster candidate.
3. `03-perturbations` — close-pair coverage and label leakage.
4. `04-context7` — version-sensitive claims against Context7 and primary pages.

## Verification plan
Board suite, routing, install coverage, skill references, full `npm run validate`,
codespell, markdownlint, `git diff --check`, isolated export, idempotence of regeneration.
