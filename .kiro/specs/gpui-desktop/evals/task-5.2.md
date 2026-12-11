# Task 5.2: installation-free Node apply preparation

## Goal and authorization

Implement only the Node producer portion after verified planner 5.1. Full Rust
framing/redaction, lifecycle, journal and native dependencies remain pending;
full task 5.2 stays unchecked. No installs, real operator targets, remote CI, push,
new dependencies or legacy rendering/policy changes. Tests use disposable fixtures.

## Ownership and downstream contract

One worker owns scripts/export-marketplace-agents.mjs, tests/export-apply.test.mjs
and narrowly required test fixtures. Parent owns shared metadata/integrity, package
validation, evals and local Git. Future Rust export_protocol consumes this exact
script-owned vfa-export/1 contract, never recomputes destinations or rendering.

Invocation is solely --apply-plan <file>; reject extra modes/selectors/options,
including help. No operation-ID flag: external engine operation binding is deferred.
Read only a bounded regular non-symlink/non-aliased plan (8 MiB maximum). Validate
shape/digest/confirmable, reconstruct original selection/options, run the SAME
planner and compare the entire canonical current plan before creating target dirs.
Never replan under changed approval. Plan digests are integrity, not authorization.

### Versioned JSONL contract fixed before implementation

All records have protocol=vfa-export/1, plan_digest=approved digest and one-based
seq. Types are apply-start, file-outcome and exactly one terminal apply-summary.
Start: file_count. Successful file record: zero-based file_index, exact planned
relative path, status=WRITTEN and final={sha256,size,mode}. Emit success only after
actual write/mode/close success, using the existing final renderer/writer.
Summary: status=SUCCEEDED or FAILED, planned, written (known emitted successes),
failed_index (null or attempted current index), unattempted, uncertain and code
(null or fixed bounded diagnostic code). No raw file contents or arbitrary error
messages in protocol. SUCCEEDED means all planned files written, uncertain=false,
failed_index=null, unattempted=0. On write failure, current effects are conservatively
uncertain, previous successful outcomes remain retained and remainder is explicitly
unattempted. No file outcome is invented for a failed current attempt.

Limit each UTF-8 record including newline to 64 KiB and total Node protocol to
8 MiB. Preflight size all success records plus reserve 64 KiB terminal capacity
before any effect; do not buffer all records. This producer limit is not proof of
the future engine's shared in-flight raw-output budget. PLAN_LIMIT/PROTOCOL_LIMIT
are explicit failures, never truncation. Await each stdout write callback and
backpressure before the next target write. Failure/EPIPE stops further writes;
failed summary is attempted only while output remains usable. Exit zero requires
a fully flushed valid success summary. Invalid preflight may emit no stdout and
nonzero diagnostic; absence/truncation is not success. No rollback/retry/deletion.

## Executable positive and negative checks

Actual CLI fixture tests compare independent expected Codex/companion bytes/modes,
force/no-skills/provider/role behavior, stable indices/sequence/counts and final
summary. Do not derive expected rendered bytes solely from production plan fields.
Changed source/catalog/script/destination/ancestor or recomputed-digest semantic
tampering rejects before writes. Invalid/oversized/nonregular/link plans and
incompatible flags fail. Deterministic disposable script-copy instrumentation may
cause real per-write failure after one success; no production fault switches.
Assert known previous effects, uncertain current file and unattempted remainder.
Closed/slow stdout, bounds and incomplete summary must never report verified
success or silently continue. Native same-user filesystem race protection and
multi-file atomicity are NOT promised; preflight/per-write checks detect changes.

## Regression, handoff and stopping

Run new apply tests, all14 planner tests, four Cursor/Kiro notice groups and actual
root validation (including coverage). Opt-in Codex marketplace installation is
UNVERIFIED, not an aggregate process-pass claim. Parent regenerates covered hashes
LAST, preserves versions/frozen approvals and commits this task separately with
both GitHub no-reply identities. Independent TypeScript/security source review;
only one parent-integrated repair pass in this shared wave. Stop if reliability
requires Rust/journal/native work, altered legacy behavior or production test hooks.

Note (2026-12-10): the "four Cursor/Kiro notice groups" came from
`tests/export-cursor-kiro-skill-notice.test.mjs`, which commit 1613089f removed
(merged through 596235c6) when Cursor and Kiro gained skill export. That notice
no longer exists; `tests/export-skill-references.test.mjs` now pins the reverse
(skills are installed and the exported agents name them).

Initial status: contract fixed before apply implementation; full task pending.

### Parent-identity requirement resolved before implementation completes

Parent independently reproduced a planner gap using committed pre-apply code:
replacing the empty nested .codex/agents directory changed its inode while the
entire plan/digest remained identical. Disposable evidence: ancestor-red.json.
Authorize only the necessary additive destination.parent_chain metadata: all
existing directory ancestors, stable device/inode/type+mode identities, excluding
mutable directory timestamps/size. Full replan must detect replacement. Apply-only
parent preparation validates original bindings and identities of its own newly
created directories, with exclusive component mkdir; missing/replaced originally
bound directories and unexpected external new parents reject rather than being
adopted. Keep legacy rendering/writing unchanged. This detects changes, not
malicious same-user races or multi-file atomicity. Required regressions exercise
both stale preflight and actual per-write replacement after one known success.

Parent integration registers the planner/apply fixture tests in a new root
validate:export-contracts gate, chained into npm run validate. Generated gate
counts and covered integrity are regenerated only after worker bytes settle.
Directory root/anchor fingerprints use the same stable directory identity subset
as parent_chain; file/source fingerprints retain their existing full data.
Sibling-directory timestamp changes alone are not native identity replacement.

## Independent review and single integrated repair

The configured TypeScript reviewer (gpt-6.1-sol/high, read-only default) found two
concrete blockers in the frozen candidate. Parent reproduced both with actual
Node CLI fixtures before repair: fully resigned array-valued platforms were
accepted and bypassed strict Codex transformation; a source of exactly64MiB
rendered to67108993bytes in the disposable path and produced a confirmable plan
but apply rejected it using the source-size rather than renderer-size bound.

Parent added two focused regression tests; both failed against the candidate.
The single integrated production repair requires a string platform before object
key lookup and validates final size against MAX_RENDER_BYTES. The permanent
render-bound regression uses a copied-script-only reduced source bound that still
fits the actual exporter, while parent separately exercises the actual64MiB
boundary. No renderer, selector or legacy-write semantics were changed to fix it.
Raw RED evidence: node-findings-red.json and review-regressions-red.log.

## Final scoped producer results

| Criterion | Status | Evidence |
| --- | --- | --- |
| Strict sole-mode/current-plan apply | PASS | Fifteen actual apply tests; malformed/stale/recomputed-digest mutations and selector/options mixing reject before effects |
| Parent identity and owned directories | PASS | Parent RED old-plan gap; new replacement/missing/mode, unexpected external and apply-created parent faults reject; unrelated sibling timestamp changes stay valid |
| Exact final/legacy behavior | PASS | All14 planner fixed-oracle cases plus15 apply cases; combined notice-file run has30 passing Node tests and four notice assertion groups, zero skips |
| Outcomes and partial effects | PASS | Real first-success/second-failure fixture retains known writes, marks current effects uncertain and remainder unattempted; no rollback/retry |
| Output reliability/bounds | PASS | Real closed stdout, delayed1800-file pipe, callback/error ordering, terminal-fd failure and copied-limit boundary fixtures; nonzero/no terminal success on loss |
| Review regressions | PASS repaired | Both new focused oracles RED first; array platforms now reject with zero target effects; actual64MiB source renders67108993bytes and applies with independently expected bytes |
| Repository integration | PASS | New validate:export-contracts runs29 apply/planner cases inside full npm run validate; complete repository gate exits0 and final covered integrity matches |
| Engine regressions/dependency pins | MISS baseline only | Both full Rust runs exit101 for exact known17/11 names, solely --lib; manifests/locks/compiler unchanged, both normal engine metadata subtrees pass |
| Full/native acceptance | UNVERIFIED | Rust parser/raw budget/redaction, single-use operation authorization, journal receipts, lifecycle/native/Desktop parity and full5.2 remain pending |

### Commands and artifact binding

```bash
node --check scripts/export-marketplace-agents.mjs
node --check tests/export-apply.test.mjs
node --test --test-reporter=tap tests/export-apply.test.mjs tests/export-plan.test.mjs tests/export-cursor-kiro-skill-notice.test.mjs
npm run manifest:write:all
npm run readme-counts:write
npm run docs-data:write
python3 tests/validate-asset-integrity.py --write
npm run validate
python3 tests/validate-asset-integrity.py
```

Note (2026-12-10): the command above names the deleted notice test; run
`tests/export-skill-references.test.mjs` in its place. The result "30 passing
Node tests and four notice assertion groups" (and the 14 planner and 15 apply case
counts) is historical: it was recorded at 97407ea7, and the test files have
changed since.

Raw evidence in the discovered ignored target wave directory: ancestor-red.json,
node-findings-red.json, review-regressions-red.log, node-final.log,
node-findings-green.json, node-actual-boundary-green.log, regenerate.log,
npm-validate.log and final-wave-results.json. Parent's independent boundary tool
uses disposable targets and literal expected Codex bytes, not production hashes
as its only oracle. The existing fixed compatibility fixtures remain unchanged.

An initial parent combined run exposed two grader/environment issues, not more
production defects: the NEW size-bound oracle mistakenly used .agents/skills
instead of the immutable legacy .codex/skills destination, and the pre-existing
7000-file overflow fixture exhausted the nearly-full host tmpfs. Parent corrected
only the new oracle against the fixed legacy contract and reran Node temporary
fixtures under ignored target storage. No existing assertion or legacy byte/mode
oracle changed; the unchanged renderer was not adapted to a mistaken expectation.

Context7 /nodejs/node primary stream docs confirmed callback/error ordering and
drain/backpressure obligations; [Node Writable documentation](https://github.com/nodejs/node/blob/main/doc/api/stream.md)
is source guidance, not runtime proof. Actual stdout tests provide local evidence.
Pipe acceptance/flush is NOT a consumer-journal durability receipt.

One reused built-in writer (serving model/effort unobservable) implemented the
producer/tests. Configured TypeScript reviewer is gpt-6.1-sol/high, read-only
default, serving identity/effective isolation unobservable. Parent independently
reproduced all blockers, integrated one two-line production repair, added two
regressions and owns validation/generation/Git. The process and producer tracks
had disjoint files; no parallel Cargo or shared-target writes occurred.

Existing destination inspection retains its legacy64MiB bound; the actual large
rendered creation test is not a claim of arbitrary-large forced re-exports. No
malicious same-user race protection, multi-file atomicity, redacted protocol,
consumer parser correctness, automatic recovery or full-task completion claimed.
Opt-in Codex marketplace installation remains UNVERIFIED, not an aggregate pass.

Final npm pack --dry-run --json confirms the actual exporter is included and
private build/eval/workflow evidence is excluded; no publication occurred. The
real slow-pipe test uses bounded timing observations of stalled writes, not a
formal all-schedules/fairness proof. Closed-pipe/fault tests and source review are
separate evidence. Final AST update completed; HTML exceeds visualization limits
and is not native visual evidence.

Note (2026-12-10): tests added or tightened in `tests/export-apply.test.mjs`:
"a source or destination changed after one write stops further writes with
partial effects recorded (R8.9)". The test "real failure after one successful
write reports uncertain current effects without rollback or invented outcomes"
now pins stderr exactly: the cause line, then the `WRITE_FAILED` line. The cause
never reaches the protocol stream (D6).

Note (2026-12-10): in `tools/vfa-tui/src/engine/export_protocol.rs` the unit test
`rejected_oversized_chunk_never_grows_the_frame_buffer` shows that a rejected
oversized chunk leaves the frame buffer at or below the record limit. It does
not cover a legal record split across chunks, after which the buffer may keep
more capacity than one record (still far below the 8 MiB job budget of R9.5).

## A9 correction: an approved plan never widens a default ACL (2026-12-11)

The owner rejected the permission widening reported as A9 (PR #255 decision-table
row 11). Before this correction, `--apply-plan` created a new file within the
directory's default ACL and then set the recorded mode with fchmod. Under a
default ACL that gives a named user `rw-`, mask `r--` and other `---`, at umask
002, the file ended at mode 664 with ACL mask `rw-` and other `r--`, so the named
user gained write access and others gained read access.

The fix is in `writeArtifact` (`scripts/export-marketplace-agents.mjs`). A file
that an approved plan creates (agent or skill, not on Windows) is opened with
the recorded mode under umask 0, for that one `open` only, and then fstatted. If
its permission bits differ from the recorded mode, the run refuses before
writing any content:

- The empty file stays in place with the ACL's mode, and stderr names it and both modes.
- The summary is `WRITE_FAILED` with `uncertain: true`.
- A re-apply of the same plan is `PLAN_STALE`.

Legacy runs and overwrites are unchanged. D6 "Modes" records the amended
contract, and the design hash in tasks.md is updated to match.

Test: "a new agent file under a default ACL gets the ACL's mode, as develop's
open() gave it; an approved plan never widens it" (`tests/export-plan.test.mjs`).
It covers three cases:

- ACL 7/0/0 at umask 022: refused.
- ACL 7/7/5 at umask 077: succeeds with the recorded 600.
- The reported named-user ACL at umask 002: refused, with ACL mask and other
  read back unchanged as `r--` and `---`. The test gives the owner entry `rwx`
  so a non-root runner can enter the directories the export creates; a new file
  still gets the owner `rw-`. The first push (`0b5c52f4`) gave the owner `rw-`,
  and CI's non-root `validate` job failed with `EACCES` on mkdir (job
  149753343199). That was a test defect: the same test fails the same way
  locally with `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH` dropped, and passes
  after the change.

Evidence:

- RED: the same test on the pre-fix exporter (detached worktree at the parent
  commit) failed with apply exit 0 where 1 was expected. A probe of the same tree
  printed mode 644 with 78 bytes written for ACL 7/0/0. For the named-user ACL it
  printed mode 664 and ACL `1:6 2:6 4:4 16:6 32:4`, which is mask widened to
  `rw-` and other to `r--`.
- GREEN: `npm run -s validate:export-contracts` (`export-plan`, `export-apply`,
  `export-review-regressions`) gave rc 0 with 100 tests, 100 pass, 0 fail and
  0 skipped, as root and again with `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH`
  dropped. That includes the cross-umask contract ("apply writes the agent mode
  the plan recorded, whatever its own umask") and the overwrite and legacy-mode
  tests.
- CLI probes:
  - Approved export under umask 077: rc 0, 7 of 7 written, agent file 600.
  - `--force` approved overwrite under the named-user default ACL: rc 0, mode 640
    and ACL `user:12345:rw-` (effective `r--`), `mask::r--` and `other::---`, the
    same before and after.

### Skill overwrites (2026-12-11, after the owner-account review of `4f207681`)

That review (P1) found that the fix covered creates only. An approved skill
overwrite records its source's mode, and `writeArtifact` fchmodded to it, so
it could widen an existing file's access ACL. The earlier D6 sentence "an
overwritten file keeps its own mode and ACL" was wrong for skill files and is
replaced. An approved plan now refuses an overwrite whose recorded mode adds a
permission bit the existing file lacks. The check runs before the file is
opened, and narrowing and keeping a mode are unchanged. Legacy runs are
unchanged.

- New test "an approved plan refuses a skill overwrite whose source mode would
  widen the destination's ACL" (`tests/export-plan.test.mjs`). The skill is
  0640 with a named user `rw-`, mask `r--`, other `---` and local bytes, and
  the source is 0644. Apply exits 1. The bytes, mode 640 and ACL
  `1:6 2:6 4:4 16:4 32:0` are unchanged, and the summary is `WRITE_FAILED`
  at the skill's index.
- Amended test "force apply restores fixed legacy bytes/modes"
  (`tests/export-apply.test.mjs`). It used to pin that an approved apply took
  0700 skill files to their source 0644, and now pins the refusal at the
  first such file, which is left as it was. Over 0777 destinations, where the
  source modes only narrow, the same apply still restores the legacy bytes
  and modes.
- RED: both tests fail on `4f207681` (apply exit 0). A probe there shows the
  0640 skill overwritten with mode 644 and ACL other widened to `r--`
  (`32:4`).
- GREEN: `npm run -s validate:export-contracts` gave rc 0 with 101 tests,
  101 pass, 0 fail and 0 skipped, as root and with `CAP_DAC_OVERRIDE` and
  `CAP_DAC_READ_SEARCH` dropped.
- Disclosed: an approved plan now also refuses a plain widening with no ACL,
  for example a 0644 destination of a 0755 skill script. A legacy run still
  widens it.

