# Rust WRITE agents: plan and decisions

Run slug: `rust-write-agents`. Base: `4b6ad973` (head of draft PR #270, not merged; this run builds on it locally).
Orchestrator: Opus 5.5. Brief: the user-attached "Rust WRITE agents | Final Master Prompt".

## Actors

- Integrator (this session): builds agents, skills, generator, gates, fixtures, runner in this repository.
- Installed writers: invoked by an authorized host (`claude -p`, Claude Code 2.1.351) in a disposable copy of a fixture crate.
- Reviewers: the existing static-review Rust agents, invoked separately on the writer's diff. The maestro stays read-only and advisory.

## Controlling facts (repository observation, 4b6ad973)

- `schemas/agent.schema.json` tier enum: static-review, read-only-runtime, mutating-runtime. No write tier; none is added.
- `tests/validate-harness-rules.py` HR-GRANT checks only static-review agents; `tests/validate-agent-tool-tiers.py` checks only Copilot adapters and permits anything for mutating-runtime. Untiered agents are skipped by both.
- The only workspace-editing precedent, `agents/aws/aws-iac-patch-executor-agent`, declares no tier and omits the Claude Code `tools` field, so it inherits every tool. No gate covers its edit or terminal capability.
- `scripts/lib/harness_base.py` renders a runtime agent's grant only on a harness the board names; an omitted grant on Claude Code or Gemini inherits all tools.
- Claude Code documentation (read 2026-12-17): subagent `tools` takes tool names only; command-scoped Bash restriction needs host settings (`permissions.allow`/`deny`, `dontAsk` mode); `permissions.blockWritesOutsideWorkingDirectories` (v2.1.314+) hard-blocks Edit/Write outside working dirs; symlinks are resolved and Edit/Write refuse a symlink path; Bash allow rules are documented as fragile, and Bash sandboxing "isn't a security boundary" and needs bubblewrap (absent here).

## Decisions (orchestrator)

D1 Tier: writers declare `mutating-runtime`, the only agent tier that may hold a mutation grant. Conflict recorded: the tier text describes production live-guards; writers target only a local authorized workspace. Gate-only semantics carry over unchanged (never auto-dispatched). Consequence accepted: board counts report writers under `guards`.
D2 Class: board data gains `class` (`reviewer` default, `writer`); unknown classes fail; the eleven existing IDs are enumerated in tests as protected static reviewers.
D3 Harness support: a per-harness `workspace_writer` fact in `catalog/harness-profiles.json`. Only Claude Code is `supported` (explicit edit tools plus host-enforced command and path rules, observed live here). Every other harness is `unsupported` with a reason; the generator writes no adapter there and the exporter refuses the writer for that platform.
D4 Grants: Claude Code capabilities `workspace-edit` (Edit, Write) and `local-shell` (Bash). Only a writer may name them (mixed grants rejected). The Bash scope comes from a generated host policy shipped in the companion skill; the export never writes consumer settings.
D5 Skills: writer skills keep `allowed-tools: Read Grep Glob` so the skill pre-approves nothing; edits and commands need host approval.
D6 Roster: the five proposed IDs, each with a companion skill, an implementation contract and two topic guides.
D7 Routing: writers are `live_guards` in the Rust taxonomy behind an imperative-implementation intent that also requires Rust context; review, explain, ambiguous and other-language tasks never reach a writer.
D8 Fixtures: std-only crates (no third-party code runs at build), evaluator and sentinel outside the writer's tree, frozen by hash; calibration proves baseline red, reference green, mutants red.
D9 Commit: the brief forbids commit, push or PR without authorization; nothing is committed in this run unless the user asks.
