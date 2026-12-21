# Orchestration

## Parent critical path

Freeze the base commit `e43cd13bc70e043ae4a23beafe0cebe5d58ab00b` on branch
`claude/busy-maxwell-ksnk54`. Record the baseline: `validate:rust-board` exits 0 with 28
tests. Note the baseline defect: `validate:asset-integrity` fails at the base because
`catalog/asset-integrity.json` is stale for `package.json` and `tests/requirements-ci.txt`
after the Dependabot merges #266 and #268. A clean git worktree confirmed it.

Then integrate the read-only findings, make changes C1 to C7, and run the refuters.
Regenerate, refresh asset integrity last on its own, run the gates, and stop before commit.

The brief names `Raishin/vanguard-frontier-agentic`. That repository is outside session
scope. The package name `@raishin/...` shows the same tree. Remotes were not rewritten.

## Packets

- `01-traceability`
- `02-roster-gaps`
- `03-perturbations`
- `04-context7`
- `05-refuter-1`
- `06-refuter-2`

## Delegation

Nine delegates ran. Four read-only research packets (01 to 04) ran as Sonnet agents. A
Haiku agent fetched the std `DefaultHasher` and `HashMap` documentation. Two Opus refuters
(05, 06) attacked the changes. Two Sonnet writers drafted into the scratchpad only: the
maestro eval cases (C6) and the first draft of these run records. No agent edited repository
source. The parent read every draft in full, corrected it, and made every repository edit.

## Agents

- Sonnet: packets 01, 02, 03, 04; the maestro-case writer; the run-record writer.
- Haiku: web fetch of the std `DefaultHasher` and `HashMap` documentation.
- Opus: packet 05 (refuter-1, 10 findings) and packet 06 (refuter-2: the seven fixes it
  checked hold; four should-fix findings and four nits, all fixed, one surviving mutant
  reproduced before the fix).

## Delegation limits

Read-only scope for every packet. Each packet has exact bounded concerns and an
evidence-only handoff. A delegate's report is a lead, not proof. The parent reads the diff
and runs the gates.

## Wait points

- Integrate packets 01 to 04 before editing.
- Integrate packet 05 findings before the second refuter wave.
- Integrate packet 06 findings, then regenerate and rerun every gate.

## Fallback

The parent reproduces any disputed or incomplete finding locally. Anything that cannot be
verified from a primary source stays out and is reported as unknown.

## Verification order

1. Red check before each change, green after, plus a negative probe or mutant.
2. Owning gates: `validate:rust-board`, `validate:maestro-routing`,
   `validate:install-coverage`, `test:skill-references`, `validate:skill-references`,
   `validate:harness-rules`.
3. Generated counts: `validate:board-counts`, `validate:readme-counts`.
4. Regenerate, then `validate:asset-integrity` refresh last on its own.
5. `validate:links`, `model-policy:check`, `lint:spell`, markdownlint, `git diff --check`.
6. Generation idempotence: two runs, identical trees.
7. Export probes: claude-code single agent, cursor bundle, `--no-skills` fail-closed.
8. Full `npm run validate`.
9. Stop before commit and ask. See the publication gate in `eval-contract.md`.
