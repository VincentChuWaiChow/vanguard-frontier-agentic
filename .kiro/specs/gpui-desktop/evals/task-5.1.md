# Task 5.1 evaluation contract

## Scope and route

User authorized task 5.1 alongside independent task 4.1, with separate local
commits. Native task 1.4 stays pending. Parent owns integration, manifests/integrity
generation, shared eval/workflow records and Git; one worker owns only
`scripts/export-marketplace-agents.mjs`, `tests/export-plan.test.mjs` and narrowly
required fixed export-plan fixtures. Do not revert other workers' edits.
One bounded independent JavaScript review and one parent repair pass. No task 5.2
apply mode, Rust export policy, root dependency/version changes, push, publication,
system install or remote CI dispatch. Parent serializes generated manifests.

## Observable checks defined before implementation

1. Add a bounded versioned `--plan-json` mode (`vfa-export/1`) to the actual Node
   CLI. It emits machine-readable plan data only on stdout; diagnostics/errors go
   to stderr with nonzero failure, never truncated success. Retain existing flags,
   selectors, alias mapping, human dry-run, skill notices and legacy text output.
2. One authoritative planner and final-artifact renderer serve preview and legacy
   execution. No parallel Rust renderer or independently recalculated destinations.
   Plan binds source/catalog/selection/options identity, canonical intended target,
   each source and expected destination state/hash, create/overwrite action,
   transformation details, exact final bytes/hash, conflicts and canonical digest.
   Unknown/invalid effects are explicit and unconfirmable; no fabricated no-op.
3. Preview creates no target file, directory, database or lock, including missing
   roots. Existing tree byte snapshots remain identical. Source/destination
   symlinks, escapes, malformed selection/metadata, destination collisions,
   non-regular files and conflicting no-force targets fail/record conflicts
   explicitly; no success plan promises writes the legacy executor would reject.
4. Codex destination-dependent skill rewrites use the same final renderer before
   writes, with no intermediate unrewritten file. Test final bytes in independent
   fixtures, including encoding/newline/file-mode behavior; source hash is not
   substituted for final-artifact hash. Include bundled companion trees and force/
   no-skills/provider/role rules, not only one happy-path agent file.
5. Fixed oracles reject wrong final bytes/digest/path/transformation/selection;
   repeated inputs produce stable canonical plan identity. Unicode/spaces and
   unrelated working directories preserve selected source/target identity.
   Missing fixtures fail rather than skip; expected data must not be generated
   by the production planner under test.
6. Run actual Node planner plus C7 existing suites: export coverage, Codex install
   and Cursor/Kiro notices. Exercise the CLI, not source-string assertions only.
   Capture legacy compatibility before modification; preserve outputs and actual
   per-path effects where unchanged, with explicit necessary safety deltas.
7. Parent regenerates asset integrity after the covered script/tests change,
   without unrelated catalog regeneration. Before its task commit, run `npm run
   validate`, spelling/Markdown, exact scope/approval/Git-identity checks and AST
   update. Commit this task only with GitHub no-reply identities; no push.

## Graders

`node --test tests/export-plan.test.mjs tests/test-vfa-export-coverage.test.mjs
tests/test-codex-plugin-marketplace-install.test.mjs
tests/export-cursor-kiro-skill-notice.test.mjs` runs planner and legacy contracts.
Parent validates actual emitted plans/target bytes and reviews all changed code.
Task 5.2 later adds apply-plan/outcome protocol tests; no premature apply claim.

Note (2026-12-10): `tests/export-cursor-kiro-skill-notice.test.mjs` no longer
exists. Commit 1613089f removed it (merged through 596235c6) when Cursor and
Kiro gained skill export, so the skip notice it pinned is gone.
`tests/export-skill-references.test.mjs` now pins the reverse: skills are
installed and the exported agents name them. The seventeen-pass tally was
recorded at 1c933119, when the old file still ran.

## Results and bounded review

| Criterion | Result | Evidence |
| --- | --- | --- |
| Machine protocol and shared renderer | PASS | Actual CLI canonical `vfa-export/1` plans, final hashes/bytes/modes, selection/options/source identity and repeated stable digests |
| No-write preview and failures | PASS | Missing Unicode/space target remains absent; existing tree/mode/mtime snapshots unchanged; links, malformed inputs, collisions and limits fail explicitly |
| Legacy compatibility | PASS | Eight fixed scenarios captured before modification; parent reran the original exporter against the new independent fixtures and matched outputs/bytes/modes, including seven forced-overwrite cases |
| Planner tests | PASS | Fourteen named tests; real subprocesses, not source-string checks; fixed expectations are not recomputed by the production renderer |
| Full C7 CLI regression | PASS aggregate; E2E UNVERIFIED | Historical combined Node tally: seventeen process passes; the opt-in Codex marketplace file may exit zero without executing E2E. Do not infer native marketplace installation from that tally; see follow-up audit |
| Review repair | PASS | Actual RED for metadata/catalog/script/outside-target hard-link aliases and machine-help stdout; both repaired, then fourteen planner tests passed |
| Repository validation | PASS | Required integrity manifest regenerated last after final covered code; full gate exits 0 on stable exporter bytes |
| Later apply/native behavior | UNVERIFIED | No apply-plan mode, authorization race-proofing, native marketplace installation or desktop execution claimed |

The TypeScript reviewer (configured Sol/high, read-only) found that O_TRUNC of an
existing hard link could modify an unplanned path, including source metadata or
an unrelated outside-target sentinel. Parent added real negative tests first:
all four alias classes exposed the flaw. Existing multi-link destinations now
fail before any write and link count is part of the destination fingerprint.
The legacy writer rechecks that fingerprint. This is an intentional safety delta
for aliased files, not a claim of protection against malicious same-user races.

The same repair rejects `--plan-json --help` before ordinary help handling, so a
successful machine response cannot contain human usage text. Plain help remains
compatible. No broader apply protocol or speculative refactor was added.

### Reproducible graders

```bash
node --check scripts/export-marketplace-agents.mjs
node --check tests/export-plan.test.mjs
node --test --test-reporter=tap tests/export-plan.test.mjs \
  tests/test-vfa-export-coverage.test.mjs \
  tests/test-codex-plugin-marketplace-install.test.mjs \
  tests/export-cursor-kiro-skill-notice.test.mjs
python3 tests/validate-asset-integrity.py --write
npm run validate
```

Actual parent logs in the session-selected temporary location:
`vfa-task-5-1-review-red.log` (two expected failing review regressions),
`vfa-task-5-1-plan.log` (fourteen passing), `vfa-task-5-1-c7.log` (seventeen
passing), `vfa-task-5-1-legacy-parent.log` (original exporter compatibility),
`vfa-task-5-1-legacy-evidence.json`, `vfa-task-5-1-integrity.log` and
`vfa-task-5-1-npm-validate.log`. Node subprocess tests use approved local-test
execution because this sandbox otherwise returns EPERM/empty pipes; no network,
installation, Git or system mutation is part of those test commands.

Note (2026-12-10): the command list above names the deleted notice test; see the
note after the Graders paragraph. Run `tests/export-skill-references.test.mjs`
in its place.

Original exporter SHA-256 from the tracked pre-change source:
`c79e3e7decbb3b9ba77f33e05145a22892bcfbf6a15231a74191a1d60e47cbac`.
Parent independently checked that hash and executed that source against the fixed
legacy oracle. Destination-dependent TOML paths normalize only the declared
`<TARGET>` token; binary data, newlines and modes remain compared literally.

### Scope and route

One builtin worker owned the script/test/fixed-fixture subtree; inherited worker
model/effort are unobservable. One configured TypeScript reviewer and one parent
repair/integration stream were sufficient. The parallel profile worker had a
disjoint Rust write set. No additional review/research wave was needed.

Commit only the exporter, its new test and fixed fixture package, required asset
integrity manifest, this eval/shared index/task status and existing workflow
records. Do not stage journal files, claim native acceptance or push. Task 1.4
remains unchecked; full Rust baseline failures stay recorded, not repaired here.

The fixed binary/newline oracle intentionally includes CRLF Markdown fixtures.
Commit whitespace checking recognizes CR-at-EOL explicitly while retaining
blank-at-EOL/EOF and space-before-tab checks; no fixture normalization, persistent
Git setting or ordinary trailing-space waiver was used.

### Follow-up evidence clarification

The [offline scenario audit](task-1.5-scenarios.md) identifies the current opt-in
Codex marketplace script's explicit SKIP/exit-zero branches. The earlier combined
Node process tally alone cannot prove that E2E ran. Actual marketplace-add/install
acceptance is UNVERIFIED without a log of enabled execution; no installation or
network attempt is authorized in this follow-up. Export-plan's fourteen actual
fixture tests and the four Cursor/Kiro notice assertions were freshly executed.

Note (2026-12-10): this task's own deviations from develop are listed in D6
"Legacy-mode differences from develop" (`design.md`), re-approved with the
amended design on 2026-12-10. The legacy oracle was
recaptured from master's exporter in d963bacb and re-baselined to develop in
596235c6, so the fixed oracle recorded above is historical.

Note (2026-12-10): a plan omits agents that were skipped because they lack the
harness variant the platform needs. They are reported on stderr only, by
ID when ten or fewer and otherwise by count
(`scripts/export-marketplace-agents.mjs`, the `skipped ... harness variant(s)`
notice). This is a known gap for 5.3.

Note (2026-12-10): exporter tests added or tightened in `tests/export-plan.test.mjs`:

- "a link anywhere in the agents tree is refused in every mode, even under an
  agent that is not selected".
- "a working directory or --repo whose name is not valid UTF-8 is refused
  instead of naming another directory". It also pins that a relative
  `--apply-plan` path from such a directory is refused, and that the
  outside-root warning still appears through a look-alike link.
- "below a directory the runner cannot search, the exporter fails with the raw
  permission error" (Linux only; as root it runs under `setpriv` without
  `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH`).

Not pinned by tests, probed by hand on Linux on 2026-12-10: the D6 `EACCES`
cases (an unreadable `metadata.json`, skill source file or destination, an
unsearchable skill directory) and the `Did you mean` line for a near miss of
`--apply-plan` or `--plan-json`. Windows (a drive-relative `--repo` such as
`C:foo`, a UNC working directory) and macOS were not run. The working-directory
check compares device and inode numbers, which some FUSE or ReFS volumes may not
keep stable.

## Exporter call latency (recorded 2026-12-10, optimization deferred)

Recorded for the merge review of this branch. No exporter code changed for it.
The branch exporter is the same from `23022aad` through `42c3bcd3`. The
baseline is `c8c6f97d` (origin/master, the same exporter as `65a63af0`). Times
are wall time per process on a 4-CPU Linux container, with rounds interleaved
between the two trees.

| Workload (`--platform claude-code ... --dry-run`) | Master | Branch | Ratio |
| --- | --- | --- | --- |
| `--role kotlin-security-engineer --provider alibaba` (rejected: "No agents found"), 12 rounds | 81.5 ms | 173.5 ms | 2.1x |
| `--role cloud-security-engineer --provider aws`, 8 rounds | 117.5 ms | 328 ms | 2.8x |
| `--provider aws --all`, 8 rounds | 121.5 ms | 403 ms | 3.3x |
| `--all`, 8 rounds | 268 ms | 1,243.5 ms | 4.6x |

The figures are medians with both checkouts at the same path depth (six
components), because the cost of path vetting grows with depth. An earlier run
with the checkouts at different depths gave 93.5 ms against 178 ms (1.9x) for
the rejected run. A bare `node -e 0` takes 27 ms.

- Cause, from one `strace -c` dry run and three CPU-profiled dry runs per
  tree: path vetting. Traced syscalls rose from 12,265 to 32,823, almost all of
  them `statx` (31 to 19,938). `loadAgents` took 163 ms inclusive against 63 ms
  on master.
- CI step `Validate (full aggregate)`, from GitHub run timestamps: 441 s at
  master `65a63af0`, 1,338 s at `23022aad`, 867 s at `49bc2b3f`, and 567 s at
  `42c3bcd3`, after `b4db57af` moved the install-coverage matrix to a worker
  pool. Unchanged steps ran up to 1.7x slower on some runs than on master's, so
  runs compare loosely.
- Budget: none applies. The R14 budgets cover Desktop startup, search,
  cancellation and navigation, not the exporter CLI or repository validation.
- Disposition: deferred. With no budget to violate there is no regression to
  fix here, and any change to path vetting needs its own security review.
