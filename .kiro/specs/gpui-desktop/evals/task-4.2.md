# Task 4.2 evaluation contract

## Scope and activation

User authorized the ready-wave sequence: 4.1/5.1, then 4.2 after 4.1's gates.
This contract is defined before journal implementation; activation waits for
verified profile ownership. Native task 1.4 remains pending. Parent owns shared
module wiring, execution, records and per-task Git commits; one worker owns only
`src/persistence/operations.rs`, `src/persistence/operation_schema.rs` and
`tests/journal_commits.rs` under `tools/vfa-tui`. Preserve other workers' edits.
No task 4.3 action admission/recovery/replay, UI, remote execution, user-profile
mutation, system installs, pushes, legacy migration or arbitrary SQL API.

## Required capability and regression checks

1. A dedicated single writer holds its SQLite connection and an
   `Arc<ProfileOwner>` for the entire connection/task lifetime. Paths alone are
   not ownership. Only the profile's separate `operations.sqlite` is opened;
   no legacy index import/reset/fallback, including after open failures.
2. Distinct application/schema identity and a transactional initial/forward
   schema are verified before mutating existing files. Refuse foreign, legacy,
   corrupt and newer stores without resetting or changing their bytes/sidecars.
   Never set an application ID merely to relabel an unrecognized existing DB.
3. Event insert and operation projection update commit atomically. Return a
   `Result<CommitReceipt, JournalError>` only after successful COMMIT, not enqueue,
   flush or ignored SQL result. Query real persisted events/projections and reopen
   the store after acknowledged commits. Duplicate operation/sequence with the
   same canonical payload is idempotent; conflicting payload is an error.
4. Operation IDs, session IDs, kind/status, sequence and bounded caller-redacted
   payload are validated. Do not infer unexecuted actions, immutable/tamper-proof
   history, privacy filtering or a new retention/deletion policy. Unknown persisted
   state must not silently become success or restart execution.
5. Inject actual SQL execution failure and COMMIT failure using temporary database
   fixtures, not a fake successful sender. Failed transactions leave neither new
   event nor changed projection. Verify actual receipt/row identity on retries.
   Writer/connection errors are explicit and worker/owner cleanup is bounded.
6. Construct a populated legacy-v4 fixture, assert its identity, hash the fixture
   and sidecars before/after refused journal open. A foreign/newer store is not
   modified by WAL/pragma/migration setup. No missing-fixture skips.
7. Test that journal/worker retention keeps the profile busy after the caller
   drops its owner reference; normal close releases it. Test fail-closed busy/open
   errors without weakening the task 4.1 OS lock. No real user database access.
8. Default/no-default `journal_commits`, profile/core/report contracts, fmt and
   strict all-target clippy pass. Compare full regression failures to the existing
   17/11 baseline; verify normal engine closure under both locked consumers and
   package bytes. No GPUI/native success inferred; task 1.6 behavioral parity and
   task 4.7 real worker-shutdown integration remain later obligations.
9. Before its separate local commit, parent runs repository validation, scoped
   spelling/Markdown, exact owned paths/frozen approvals, AST maintenance and
   explicit GitHub no-reply author/committer guards. No push. Keep each other
   task's changes out of this commit.

## Route and graders

One bounded implementation objective, one independent Rust source review and
one parent repair pass. No recursive agents or parallel Cargo commands. Required
test target: `cargo test --manifest-path tools/vfa-tui/Cargo.toml --locked --test
journal_commits`, repeated with `--no-default-features`. Use explicit temporary
profiles and independent row/hash expectations; never actual operator stores.

Status: activated after verified task 4.1 commit
`5bbe9bf921f9799e9e6a62fa2403a1a45845de91`. Scoped Linux journal checks now
pass; full known baseline gates remain non-green and native/lifecycle integration
remains unverified. Use the existing rusqlite dependency, no manifest change.

The initial schema may include a fixture-defined v1-to-v2 session lookup index
migration to exercise genuine transactional forward changes. This is not a claim
that a historical journal version was deployed. Existing rollback-journal stores
are inspected read-only before writable open; unrecognized/WAL-format stores
fail closed rather than initializing sidecars. Use a bounded 32-request channel
and finite SQLite busy timeout. No general SQL/fault-injection API is allowed.

Note (2026-12-10): one case opens the store writable before the read-only
schema inspection, so SQLite can play a hot rollback journal back: since
ebf828f5, a store whose on-disk header identifies it as this journal. The
journal must pass the same private-file rules as the store, and every identity
and schema check runs again on the recovered bytes. Any other file beside a
journal, including one shorter than the 100-byte SQLite header or one with a
zero header, is refused before playback.

A new store is built and committed under `operations.sqlite.new`, then
published at the journal path with a hard link, which fails rather than replace
a file that has appeared there, and on Unix the directory is synced. With no store
published, the next open discards whatever an interrupted creation left under
that staging name. Beside a published store it removes that name only while it
is the store's second link (a crash between the link and the unlink, recognized
by device and inode on Unix), and leaves any other file there. A file
at the journal path was therefore published complete, so an empty file, a file
truncated outside SQLite (also inside its last page) or a torn first commit
there is refused, never initialized. This fixes the earlier review finding that
a populated store truncated to zero bytes reopened empty, against D8 "never
reset data". A rollback journal or WAL sidecar beside an absent store is refused
rather than deleted. On a filesystem without hard links, creating a journal
fails with the I/O error; there is no fallback. Off Unix no second link is
recognized, so a crash between the link and the unlink leaves
`operations.sqlite.new` as a second link to the store until the journal path is
absent; no open reads it (reasoned from the code, not run on Windows). A file
that an earlier build left at the journal path (an empty reservation or a torn
first commit) is now refused rather than initialized; no CLI or Desktop code
opens the journal yet, so no installed profile is known to hold one. Whole-page
truncation is refused by SQLite's own check (the header still counts the
missing pages), not by the whole-pages check; the truncation test covers
lengths of one page, half the store and one page short.

An open waits for journal requests in flight, because closing any descriptor of
the store drops every POSIX lock this process holds on it, SQLite's included.
The open fence is process-wide, so an open pauses the requests of every journal
in the process while it runs. Float payloads read back exactly as written
(serde_json `float_roundtrip`), so a stored float payload is no longer refused
as noncanonical when it is read back.

Tests in `tests/journal_commits.rs`:
`hot_rollback_journal_of_an_owned_store_is_recovered_not_refused`,
`a_new_journal_is_published_complete_private_and_alone`,
`zero_length_store_is_refused_not_initialized`,
`populated_store_truncated_outside_sqlite_is_refused_byte_for_byte`,
`interrupted_creation_does_not_poison_the_journal_path`,
`creation_that_fails_mid_commit_leaves_the_journal_path_absent` (Unix),
`a_file_under_the_staging_name_beside_a_store_is_left_alone`,
`rollback_journal_without_its_store_is_refused_not_discarded`,
`torn_first_commit_at_the_journal_path_is_refused_byte_for_byte`,
`unidentified_files_beside_a_rollback_journal_are_refused_before_playback`,
`float_payloads_read_back_as_they_were_written` and
`an_open_waits_for_a_journal_request_in_flight`. In
`src/persistence/operation_schema.rs`, the unit test
`open_keeps_the_sqlite_locks_of_a_request_in_flight` covers the lock case
(Linux) and `creation_never_replaces_a_file_at_the_journal_path` the publish.

Context7's `/rusqlite/rusqlite` documentation identifies read-only OpenFlags,
fallible consuming `Transaction::commit` and default rollback-on-Drop behavior.
Parent also inspected the installed 0.32.1 `src/transaction.rs`: `commit` executes
COMMIT and propagates failure; Drop calls `finish_`, which rolls back unless the
connection is already in autocommit. These are source facts, not passing tests.
The actual SQL execution/COMMIT/migration failure cases must still demonstrate
real persisted-state rollback on the selected dependency version.


## Results and bounded review

| Criterion | Result | Evidence |
| --- | --- | --- |
| Isolation and ownership | PASS Linux | Dedicated thread retains Connection and Arc owner through actual close; caller drop keeps profile Busy; close/open-error paths release ownership |
| Real commit receipts | PASS | Independently queried committed row IDs and projection, actual reopen, canonical UUID/time/JSON retry and stable receipt; gaps/conflicting duplicates reject |
| SQL and COMMIT failure | PASS | Real projection-abort trigger and deferred-FK COMMIT failure leave neither new event nor advanced projection; retry succeeds only after fault removal |
| Store identity and preservation | PASS | Distinct application/meta/version, private file checks, populated legacy-v4/WAL sidecar hashes, foreign/newer/corrupt/unsupported-WAL/schema refusals without reset |
| Forward migration | PASS fixture-defined | v1 core tables to v2 session index preserve actual rows; injected metadata-update failure rolls DDL/version changes back byte-identically |
| Persisted consistency | PASS | Parent RED reproduced valid-looking false success; eight actual SQL mutation cases now reject mismatched, missing, cross-operation or stale projection links on reads, retries and advances without repair |
| Journal/profile/core/report tests | PASS | Thirteen journal, eight profile and five core tests per mode; eleven default/ten no-default report tests; no missing-fixture skips |
| Rust regression | MISS existing baseline | Full suites exit 101 for exactly the same seventeen default/eleven no-default failures; actual names compared, not only totals; one existing ignored doctest |
| Format/clippy/dependency/package | PASS | Both strict all-target clippy modes, fmt, actual normal dependency closures under both locks and 31 negative fixtures; verified normal package/source bytes and packaged no-default build |
| Repository validation | PASS | Covered Node/catalog/config inputs unchanged from task 5.1; actual full repository gate exits 0 with functioning subprocess pipes |
| Native and lifecycle integration | UNVERIFIED | Other OS/ACL behavior, GPUI/native task 1.4, action admission/recovery, caller redaction, real shutdown integration and legacy MSRV remain separate obligations |

The configured Rust reviewer (`gpt-6.1-sol/high`, read-only default) found that an existing
projection with a valid but false SUCCEEDED status could disagree with its event
and still be returned successfully. Duplicate retries also bypassed projection
validation. Parent reproduced the flaw with the actual Rust API before repair.
The integrated fix validates a projection against its latest referenced event
before reads/retries/advances, without recursive decoders or history repair.
Eight SQL mutation classes exercise status/payload mismatch, wrong/missing or
cross-operation links, missing projection/event and a consistent-looking stale
projection. Old retries against an intact newer projection still pass unchanged.
This detects logical inconsistencies; it is not a tamper-proof-history claim.

Parent also made database/sidecar byte snapshots avoid a second read handle to
the actively locked owner file, preserving the task 4.1 Windows lock semantics.
Native Windows execution remains unverified, not inferred from this test repair.

Note (2026-12-10): corrections to the records above.

- The "Thirteen journal" tests are the count at that time. The file now holds
  36 tests (30 at 42c3bcd3, 21 at 69d97220).
- The "legacy-v4" fixture is a v5 index after master's migration 005 (audit hash
  version): `populated_legacy_index_and_live_wal_sidecars_are_byte_preserved`
  asserts schema version 5.
- R10.1 operation linkage (action, source and destination identities, redacted
  options, authorization event) is left to the start-event payload of callers
  that are not built yet: the only start event built today, the inert probe in
  `engine/evidence.rs`, carries none of it (payload
  `{"effects":"none_verified"}`). The journal schema checks only the payload
  shape and does not enforce those fields.
- One journal test makes a real disk write fail, on Unix:
  `creation_that_fails_mid_commit_leaves_the_journal_path_absent` re-runs itself
  as a child process limited to 512-byte files (RLIMIT_FSIZE, SIGXFSZ ignored),
  so the new store's first commit fails. It fails when the store is built at
  the journal path instead of under the staging name: on `42c3bcd3`, which
  builds it there, the failed creation leaves `operations.sqlite` behind. On
  `42c3bcd3` the file's 36 tests give 30 passed and 6 failed (zero-length,
  truncated, interrupted creation, failed creation, torn first commit and
  rollback journal without its store). The generic SQL and
  COMMIT failure tests
  (`real_projection_sql_failure_rolls_back_the_inserted_event`,
  `actual_deferred_constraint_commit_failure_rolls_back_both_rows`) cover the
  commit-failure path for existing stores.
- The Display strings of journal errors are not Desktop claims under R10.8.

### Exact commands and evidence

```bash
manifest=tools/vfa-tui/Cargo.toml
# Repeat test/clippy/full commands with --no-default-features.
cargo +stable test --manifest-path "$manifest" --locked --offline \
  --test journal_commits --test profile_ownership \
  --test core_contracts --test report_service_contracts
cargo +stable clippy --manifest-path "$manifest" --locked --offline --all-targets -- -D warnings
cargo +stable test --manifest-path "$manifest" --locked --offline --no-fail-fast
cargo +stable fmt --manifest-path "$manifest" --check
python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path "$manifest" --self-test
python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path "$manifest" \
  --consumer-manifest tools/vfa-desktop/Cargo.toml
npm run validate
```

Parent logs: `vfa-task-4-2-review-red.log` (one expected failing runtime regression),
`vfa-task-4-2-{default,no-default}-{contracts,clippy,full}.log`, `fmt.log`,
`boundary-self.log`, `boundary-desktop.log`, `package.log`,
`package-no-default.log`, `grade.log`, `grade-evidence.json` and
`npm-validate.log` in the session-selected evidence location. The JSON binds final
source/test hashes, exact commands, exit codes, full failure identities and the
package hash. Packaging uses a tracked-HEAD source snapshot plus only this task's
three production files, with normal Cargo verification; new package bytes match.
There is no dirty/no-verify/publication bypass or altered fixture expectation.

The temporary build filesystem filled during the first compile (no-space error,
not a test result). A fresh compact ignored target on the larger checkout
filesystem, debug info disabled and incremental compilation off, completed all
Rust graders. This changes only local build artifacts, not manifests, compiler,
feature flags or baseline expectations. The original cache was not deleted.

A diagnostic in-checkout temporary directory made workspace-detection negatives
find the real enclosing checkout. The original task 4.1 binary reproduced both
extra unit failures under that same bad test context. Parent preserved the
failed-run log and generated seed as ignored evidence, then restored the
outside-checkout temporary root used by the baseline full suites. All tests ran
again, including the workspace negatives/property test; no production/test
assertion was changed or waived for that environmental issue. The final failure identities are exactly 17/11.

### Scope and route

One reused builtin implementation worker owned the two new production modules
and new journal test; inherited serving model/effort are unobservable. One reused
configured Rust reviewer supplied the bounded source challenge. Parent owns
shared wiring, one integrated repair, actual serialized graders and Git. This is
the smallest dependency-respecting route after the profile task, with no extra
worker/review/research wave and no parallel Cargo invocations.

Commit only `src/persistence/mod.rs`, new `operations.rs`/`operation_schema.rs`,
`tests/journal_commits.rs`, this eval and shared task/index/workflow records.
Manifests, both lockfiles, profile/export code, legacy persistence, frozen
approvals and compatibility goldens remain unchanged. No integrity regeneration
is needed for tools/spec/workflow-only changes. Task 1.4 stays unchecked; no push.

Final spec structure/negative mutants, scoped spelling/Markdown, frozen inputs,
exact scope and AST update pass. The generated HTML graph exceeds its size limit;
this does not affect the successful AST update or provide native visual proof.

Note (2026-12-18): the journal suite has now run natively on the Windows 11
reference host (evals/windows-native-continuation.md). The off-Unix outcome
described above as "reasoned from the code, not run on Windows" was observed:
after an interrupted creation, `operations.sqlite.new` stays beside the store,
the receipt still reads back, and once the journal path is removed the next
open discards it and builds a new store. `interrupted_creation_does_not_poison_the_journal_path`
now asserts that on Windows. `an_open_waits_for_a_journal_request_in_flight`
failed there under parallel load because the process-wide open fence let
another test's open delay the append. The fence itself was not at fault, and
the test now runs alone in a re-executed child. With the fence removed, that
test fails (reported by the agent that made the fix; not re-run by the
orchestrator).

Note (2026-12-18, file identity): the journal store and its rollback journal
are now opened no-follow on Windows. Each handle must be the file its name
identified, using the native identity of task 3.1. A staging name that is a
second link to the store is now recognized and removed, as on Unix; the
outcome described in the note above (the staging link stays) is superseded.

`windows_linked_journal_or_sidecar_is_refused_as_found` asserts that a linked
journal or sidecar is refused. On this host the junction is stopped by the
path-level checks that already existed before the new open runs. The recheck
of the rollback journal just before playback has no test that fails when it is
reverted to a presence check; Unix has the same gap.

Owner and ACL checks and the parent-directory flush are still not implemented
on Windows (evals/windows-unverified.md).
