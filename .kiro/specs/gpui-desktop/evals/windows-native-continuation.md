# Windows native continuation (2026-12-18)

Work on the Windows obligations listed in `evals/windows-unverified.md`, run on
the Windows 11 reference host (evals/task-8.2.md, "Owner decision
(2026-12-18): Windows 11 reference host"). Each section records what ran and
what it proves. Nothing here checks a task: every task stays unchecked until
its full criteria and dependencies pass.

## Native baseline of the engine and TUI workspace

The first native Windows run of the `tools/vfa-tui` workspace (members
`vfa-tui` and `vfa-engine`). CI builds these test binaries on Windows with
`--no-run` and never runs them.

Command, from `tools/vfa-tui` at commit `417c8f52`, rustc 1.99.1:

```powershell
cargo test --locked --no-fail-fast
```

Result: 9 tests failed in three targets; every other target passed.

| Target | Result | Failing tests |
| --- | --- | --- |
| `vfa-engine` lib | 674 passed, 4 failed | `catalog::loader::tests::present_but_unusable_catalog_files_keep_their_cause` and `models::gate::tests::read_gates_keeps_a_present_unusable_package_json_distinct_from_absent` ("could not open: Access is denied. (os error 5)" where "not a regular file" is expected); `catalog::watcher::tests::retry_recovers_a_swapped_workspace_that_holds_the_catalog` (Access is denied); `federation::registry::tests::resolve_existing_path_is_available` (a Windows path in a TOML basic string fails to parse) |
| `vfa-engine` `journal_commits` | 31 passed, 2 failed | `an_open_waits_for_a_journal_request_in_flight` ("an open ran while a request was in flight"); `interrupted_creation_does_not_poison_the_journal_path` (`operations.sqlite.new` left beside `operations.sqlite`) |
| `vfa-tui` lib | 208 passed, 3 failed | `export_builder_enter_navigates_to_confirm_with_valid_path`, `execute_export_refused_while_model_policy_stage_pending`, `export_confirm_esc_goes_back_to_builder` (mode stays `ExportBuilder`) |

Targets that passed in full include `process_contracts` (9), `output_budget`
(15), `streaming_redaction` (15), `profile_ownership` (6), `evidence_recovery`
(21), `export_protocol` (16), `governance_contracts` (22), the engine and TUI
integration and property tests, and `report_service_contracts` (19). Many of
these suites gate Unix-only cases out with `cfg(unix)`, so a pass proves only
the cases compiled for Windows.

## Foreground bridge scenario on Windows (task 1.5)

`tools/vfa-desktop/tests/native_smoke.rs` accepted `--scenario bridge` only on
Linux. The port admits the `windows` backend on a Windows x64 MSVC host and
maps a `Win32` window handle to `windows`; every other check is unchanged.
macOS stays excluded because its event loop exits inside `cx.quit()` and the
scenario writes its evidence after the loop returns.

Commands, at the working tree on top of `417c8f52`:

```powershell
cargo +1.99.1 test --manifest-path tools/vfa-desktop/Cargo.toml --locked --test native_smoke -- --scenario bridge --backend windows --evidence-dir "$ev"
```

| Criterion | Result | Evidence |
| --- | --- | --- |
| Desktop fmt, check, both clippy commands, headless tests | PASS | exit 0; 16 tests passed |
| Windows bridge, pass^2 | PASS, 2 of 2 | `outcome` `PASS`, child exit 0, no time-out; 716 ms and 635 ms; `observed_backend` `windows`, 6 painted quads, `foreground_report_delivered`, `runtime_stopped` and `engine_host_joined_off_foreground` true, the join on a thread other than the foreground thread |
| Wrong backend on Windows | PASS (negative) | `--backend macos` and `--backend x11` exit 1: "Choose x11/wayland, macos ARM64 or windows x64 MSVC on that native host" |
| Linux regression under WSLg (WSL, not native Linux) | PASS | X11: 6 painted quads; Wayland: 10; both report delivered and host joined off the foreground thread; built in WSL with 1.99.1 |

Evidence files, SHA-256. The raw directories are not committed.

| Run | File | SHA-256 |
| --- | --- | --- |
| Windows 1, `%TEMP%\vfa-win-bridge-20261218-174728` | `bridge-windows-33596-1797601653227489600.json` | `8a883085513a6ec1de619f8432491b890ab72c3bf3809543324508431b941ec6` |
| Windows 1 | `bridge-windows-33596-1797601653227489600-observation.json` | `9d7b21e033a4612edaa279e4b881da9f482d45a35293cae7871f3192f1f6bcda` |
| Windows 2, `%TEMP%\vfa-win-bridge-20261218-174736` | `bridge-windows-39632-1797601656909472600.json` | `8ee1acf3d1aa12425c4f46acf39c0fda78563b00112bf10544808fac69a6f93f` |
| Windows 2 | `bridge-windows-39632-1797601656909472600-observation.json` | `9d7b21e033a4612edaa279e4b881da9f482d45a35293cae7871f3192f1f6bcda` |
| WSLg X11 | `bridge-x11-748448-1797601853281346205.json` | `cf8c9317638869678f62ae4b9482f32951382748c7da6dd0e12b60b6a723bcaf` |
| WSLg Wayland | `bridge-wayland-748584-1797601858586997223.json` | `68591434afb18d3ef8f5f18c287efaa7a8bdaba7eb8ff387e873035b3df71a50` |

Both Windows runs record `binary_sha256`
`96daeecdf41047ffee6669980e6f5935b4ebe2467af12a251868c2c47cede5f1` and
`lockfile_sha256`
`f9a775c9bd630756749dd3236436994fbaec95b37036423fda8a889d88bf2a9b`; their
observation files are byte-identical.

This is native runtime verification of the bridge scenario on Windows under
R12.5. Task 1.5 stays unchecked: its other obligations, including macOS and
native Linux, remain.

## Native baseline fixes (engine and TUI)

All nine baseline failures are fixed. Each was diagnosed and fixed by one
agent and reviewed by a second agent that tried to refute the fix. The
orchestrator then corrected the watcher and the path validator itself.

| Failure | Cause | Fix | Kind |
| --- | --- | --- | --- |
| loader and gate "not a regular file" | `CreateFileW` opens a directory only with `FILE_FLAG_BACKUP_SEMANTICS`, so the open failed before the type check on the handle ran | `open_catalog_file` sets that flag on Windows; a directory now opens read-only and the handle check reports "not a regular file" as on Unix | product |
| watcher `retry_recovers_a_swapped_workspace_that_holds_the_catalog` | notify's Windows backend keeps a directory handle on every watched root, and Windows refuses to rename a directory while a handle is open below it, so the catalog's own watch locked the workspace that held it | on Windows a root that another recursive root contains, both as written and canonically, keeps no watch of its own while that containing watch is in place; otherwise it is watched as before, and a catalog watch failure is still an error | product |
| registry `resolve_existing_path_is_available` | the test wrote a Windows path into a TOML basic string, where `\U` is an escape | the test encodes the path through the `toml` crate | test |
| journal `an_open_waits_for_a_journal_request_in_flight` | the open fence is process-wide, so other tests' opens delayed the append until after this test's open | the test re-runs itself alone in a child process | test |
| journal `interrupted_creation_does_not_poison_the_journal_path` | the test asserted the Unix-only outcome everywhere | Windows now asserts the documented outcome (the staging link stays, and the next open after the journal path is removed discards it) | test |
| TUI export builder (3 tests) | the tests used `/tmp`, which Windows resolves to a missing `<drive>:\tmp`; behind it, the engine's argument validator rejected every backslash, so no native Windows path could be an export target (R12.3) | the tests use the native temp directory; the export target goes through a new `validate_path_argument` that admits `\` on Windows only | test and product |

Two review rounds tightened the watcher fix. A nested root now gives up its
own watch only when the containing watch would report its changes under the
same spelling, because `classify_path` compares spellings and the containing
watch reports events as its own path joined with the names found on disk. So
the nested root must start with the containing root as written, and the rest
of its path must equal its on-disk form below that root, in exact case. A
nested root written in another case, with `..`, or through a junction (to
elsewhere, or to elsewhere inside the root) keeps its own watch. Only a watch
that is in place and recursive counts as containing: a non-recursive watch of
the same directory, such as the registry parent, does not, and a failed
workspace watch cannot leave the catalog silently unwatched. A registry
parent that is itself a workspace root is covered by that root, so a retry
never re-watches the directory non-recursively, which would replace its
recursive watch for a moment and could miss catalog changes.
`containing_roots_requires_containment_as_written_and_canonically`,
`only_a_recursive_listing_covers_a_nested_root` and
`a_registry_parent_that_is_a_workspace_keeps_one_recursive_watch` cover these
cases. Three mutation probes killed their mutants: dropping the as-written
check, dropping the on-disk check below the root, and dropping the same-path
rule for the registry parent each made a test fail.

Limits of the watcher fix:

- **It does not reach production.** Both production callers
  (`WatchedSourceSession` in `tools/vfa-engine/src/engine/session.rs` and
  the TUI in `tools/vfa-tui/src/main.rs`) pass no workspace paths. They watch
  `<root>\catalog` recursively and `<root>` non-recursively, and a
  reviewer's probe showed that this layout still blocks renaming `<root>`
  on Windows while the watcher runs. Only the catalog-inside-a-workspace
  layout of the public API is fixed.
- **Short names.** A nested root written with its long name may still be
  reported under its 8.3 short name, which Windows leaves unspecified.
- **Lost file-ID cache.** Handing a nested root over to its containing watch
  drops that root's cached file IDs, which weakens rename pairing but not
  event classification.

`validate_path_argument` keeps every other rejected character. `(`, `)`, `&`
and `?` are legal in Windows paths but stay rejected, so `C:\Program Files
(x86)\...` and verbatim `\\?\` paths are still refused as export targets.
That is a deliberate fail-closed limit, and R12.3 stays partial. The export
runs `node` with an argument list, never through a shell. A reviewer passed
native paths with trailing backslashes, spaces and an embedded quote to a
real `node` through that route, and each arrived as one exact argument. The
TUI tests use the native temp directory as the target, so they fail on a
host whose temp path contains a rejected character such as `(`.

Gates, in a clean worktree holding only these changes on top of `3e2cc3ee`,
rustc 1.99.1, from `tools/vfa-tui`:

| Gate | Result |
| --- | --- |
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0, no warnings |
| `cargo test --locked --no-fail-fast` | exit 0; 1345 passed, 0 failed (engine lib 683) |
| Desktop gates (`tools/vfa-desktop/README.md`: fmt, check, both clippy commands, headless tests) | exit 0; 16 tests passed |

## Exporter Node suites on Windows

The four `tests/export-*.test.mjs` suites had 17 failures on Windows. None was
an exporter defect: `scripts/export-marketplace-agents.mjs` is unchanged.

- **Modes (11 tests).** Windows has no POSIX permission bits: Node reports
  0o666 for a writable file and 0o444 for a read-only one. On win32 the mode
  oracles are compared through `winMode`, so a stray read-only attribute
  still fails.
- **POSIX-only setups (2 tests).** The ancestor-mode case uses the read-only
  attribute. On win32 the stdout-failure case injects the error through the
  stdout write callback, because closing descriptor 1 does not disconnect
  Node's stdout there. That exercises the exporter's write-callback error
  path, not a real OS handle failure.
- **Symbolic links (3 tests).** This host lacks
  `SeCreateSymbolicLinkPrivilege`. Directory cases use junctions, which need
  no privilege and which the exporter refuses as links. Each file-link case
  is reported as skipped with that reason, never as passed. A junction at the
  plan path is an added case.
- **Never widen (1 test).** D6's never-widen rule (A9) is defined on POSIX
  bits, and the exporter skips it on win32 on purpose. No Windows rule is
  specified, so that half is a skipped subtest naming the gap. The forced
  restore of bytes and modes still runs.

Result on this host: `node --test` over the four suites gives 107 tests, 65
pass, 0 fail, 42 skipped (37 pre-existing POSIX-only skips and 5 new ones).
Off win32 every change is a no-op by construction: `winMode` returns its
input, the symlink probe is not run and links are created as before. That
was checked by reading the code. No Linux run was possible here, so CI's
`validate:export-contracts` is the first Linux run.

Still open: the Windows counterpart to D6's mode rules and to A9; two exporter
behaviours that may conflict with D6 on Windows (a read-only agent source
yields a read-only exported agent file; a forced overwrite of a read-only
agent destination records 0o666); and an unchecked race on win32, where
`writeArtifact` does not re-check the opened file's identity after
`checkPath` because Windows has no `O_NOFOLLOW`. The exporter treats
same-user races as out of scope.

## Windows owned Job launcher (task 2.3)

Run on the Windows 11 reference host (`x86_64-pc-windows-msvc`, rustc
1.99.1) against base commit `dc5f2586`; the work is committed together with
this section. The code is `tools/vfa-engine/src/subprocess/windows.rs`
(new), with changes in the engine's subprocess and gate executors and in
`tools/vfa-tui/src/app.rs`.

### What was built

- Every engine launch (`SubprocessExecutor::spawn`, `spawn_spec`,
  `spawn_bounded`, `spawn_bounded_redacted`) is created with
  `CREATE_SUSPENDED`, assigned to a fresh unnamed Job Object (non-inheritable
  handle) whose only limit is `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (never
  `BREAKAWAY_OK` or `SILENT_BREAKAWAY_OK`), then resumed.
- Resume checks: the primary thread is found by a Toolhelp thread snapshot
  (exactly one thread required) and opened with `THREAD_SUSPEND_RESUME |
  THREAD_QUERY_LIMITED_INFORMATION`. `GetProcessIdOfThread` must equal the
  child pid, and `ResumeThread` must report a previous suspend count of
  exactly 1.
- Any containment failure (create job, assign, find thread, resume)
  terminates the suspended child with `LAUNCH_ABORT_EXIT_CODE`
  (0x56464101) and reaps it while the job is still held, then returns
  `Contained`. If that cleanup fails it returns `Uncontained`.
- A job stop uses exit code `JOB_TERMINATE_EXIT_CODE` (0x56464102). The
  empty-job bound `JOB_EMPTY_BOUND` is 5 s.
- "Observed empty" means: within the bound, the job's accounting counts no
  active process and every pinned member is signalled. Members are pinned
  (opened by pid with `SYNCHRONIZE`, kept only if `IsProcessInJob` confirms
  membership, as a pid-reuse guard) just before every job stop and on every
  10 ms poll of the observation. Reason: a review probe measured the
  accounting count reaching 0 about 0.5–0.8 ms before a terminated member's
  process object is signalled.
- `cancel()` terminates the job, then reaps the root and observes the job
  empty within one shared 5 s deadline. Failure is `Err`.
- A bounded stop or timeout (`spawn_bounded`) terminates the job. An
  unobserved drain is `io_error` `JobDrain`; a failed stop is `JobStop`.
- When the root exits first on its own, a bounded completion and
  `SubprocessHandle::wait()` terminate any member still in the job and
  require it observed empty (bounded: `io_error`; `wait()`: `Err`).
- `OutputCompletion::descendant_cleanup_verified` is true on Windows only
  when the root was reaped, every job stop succeeded, the job was observed
  empty and no pipe was abandoned without EOF. On Unix it stays false
  (unchanged).
- TUI (`tools/vfa-tui/src/app.rs`): the tick loop hands each finished handle
  to a detached `wait()` and each timed-out handle to a detached `cancel()`,
  and logs a cleanup error with `tracing::warn!`. The gate executor, the TUI
  cancel actions and `check_timeout` log a cancel error instead of
  discarding it. On Unix the TUI timeout branch now runs `cancel()`
  (SIGTERM to the group, 5 s grace, SIGKILL) instead of dropping the handle
  (kill-on-drop of the root only).
- Test helper `tools/vfa-engine/tests/support/process_helper.rs`:
  `#![forbid(unsafe_code)]` is relaxed to `#![deny(unsafe_code)]` with one
  `#[allow(unsafe_code)]` Windows-only function that calls
  `SetHandleInformation` to clear `HANDLE_FLAG_INHERIT` on the root's own
  stdout and stderr. std on stable cannot spawn a Windows child that does not
  inherit the engine's pipes (`CommandExt::inherit_handles` is nightly-only).
  This is needed only to build a descendant that outlives the root without
  holding the pipes.
- `windows-sys` `=0.61.2` is added as a `cfg(windows)` dependency of
  `vfa-engine` (features `Win32_Foundation`, `Win32_Security`,
  `Win32_System_JobObjects`, `Win32_System_Threading`,
  `Win32_System_Diagnostics_ToolHelp`). 0.61.2 was already in both consumer
  locks; each lock gains one line.

### Correction of the record

The first version of task 2.3 was reported locally as passing on the strength
of the 3 unit tests and `process_contracts` only. It actually broke 2 of the
15 Windows `output_budget` tests
(`stop_grace_bounds_wait_when_a_descendant_escapes_the_group` and
`export_is_incomplete_when_stdout_ends_without_eof`), because the Job now
kills the descendant those tests expected to survive. Those two tests now
keep their Unix assertions under `cfg(unix)` and assert the Windows contract:
both pipes reach EOF, no `io_error`, the descendant is gone and cleanup is
verified.

### How it was reviewed

Four adversarial review rounds (Opus reviewers in isolated worktrees, with
mutation probes). Each round's findings were fixed by an Opus implementer or
the orchestrator.

- Round 1: reject. The `output_budget` regression; bounded stop untested;
  `wait_empty` and resume-failure cleanup untested; README overclaims.
- Round 2: accept with fixes. Root-first exit not observed; resume checks
  untested.
- Round 3: accept with fixes. "Job empty" was observed about 0.5–0.8 ms before
  the member is signalled; the fail-closed verdict was untested; the TUI
  dropped handles.
- Round 4: accept with fixes. The pid-reuse guard and TUI cleanup were
  untested; the README list was incomplete. The orchestrator closed these.

Mutation probes, each applied alone and restored byte-identical. Each one
below is killed by at least one test:

- no job assignment
- `BREAKAWAY_OK` on the job
- no `CREATE_SUSPENDED`
- `cancel()` back to a direct-child kill
- bounded `stop_job` a no-op
- `wait_empty` returns `Ok` at once
- resume-failure cleanup skipped or forged
- previous-count check removed
- thread-owner check removed
- natural-exit job stop removed (bounded and `wait()`)
- `wait_empty` skipped on the natural path (bounded and `wait()`)
- `terminate()` does not pin
- pinning only at entry instead of every poll
- `IsProcessInJob` guard removed
- `descendant_cleanup_verified` forced true
- TUI finished branch back to drop
- TUI timeout branch back to drop

One mutant survives: `pipe_abandoned` forced false at the call site. The pure
verdict function itself is unit-tested; the call site that feeds it is not.

### Gates

Run in a clean git worktree holding exactly this wave's files, at base
`dc5f2586`.

| Command | Result |
| --- | --- |
| `cargo +1.99.1 fmt --all --check` | exit 0 |
| `cargo +1.99.1 clippy --all-targets --locked -- -D warnings` | exit 0 |
| `cargo +1.99.1 test --locked --no-fail-fast` | exit 0; 1372 passed, 0 failed, 1 ignored, 24 test targets (1345 passed at `dc5f2586`); includes vfa-engine lib, `process_contracts` 18 (9 before task 2.3), `output_budget` 15, `streaming_redaction` 15 |
| `cargo +1.99.1 check --manifest-path ../vfa-engine/Cargo.toml --no-default-features --lib --locked` | exit 0 |
| Desktop gates under the Desktop lock: fmt, check, clippy `--all-targets`, clippy `native_smoke`, test | all exit 0; 16 tests (bridge 4, engine_contracts 7, process_contracts 4, ui 1) |
| Stability: the Windows Job tests, serial runs and concurrent binaries | 5–10 serial runs and 3 rounds of 3 concurrent binaries, no failure |

### Deviations and residuals

- **Create-in-job not used.** D7 says to use a create-in-job facility where
  available. `PROC_THREAD_ATTRIBUTE_JOB_LIST` needs std's
  `spawn_with_attributes`, which rustc 1.99.1 rejects (E0658,
  `windows_process_extensions_raw_attribute`, nightly-only). The
  suspended-create, assign, resume fallback is used instead. Residual: if the
  engine dies between create and assign, a suspended child that never ran is
  left orphaned. No test probes that crash window, although the design.md D7
  Windows probe list asks for it.
- Processes created outside the job (for example by a service acting for the
  child) are not reached.
- Under a foreign job that forbids nesting, assignment fails and the launch
  fails closed.
- Residual of "observed empty": a member that leaves the accounting before the
  first pin, or is created and exits between two polls (about 10 ms), is seen
  only through the accounting count.
- Remaining unobserved paths: a caller that drops a handle without `wait()` or
  `cancel()` (kill-on-close only); the TUI fallback with no async runtime
  (logged, dropped); a detached TUI cleanup task still running when the TUI
  quits; `check_timeout` after a failed cancel (logged); unreachable early
  returns where pipes are unavailable.
- On Windows a `spawn_bounded` timeout now kills a pipe-holding descendant, so
  stdout reaches EOF. An export whose protocol is complete is still reported
  with `stop_reason` `Timeout`. Accepting or rejecting that result is task
  2.4's decision (R9.8). On Unix the same case stays `Incomplete`.
- Untested: an abandoned pipe on Windows (it needs a holder outside the job).
  The call site that feeds it into the verdict survives a mutation.
- Not done in 2.3: the structured-launcher half of R15.3 for real callers. The
  TUI and gate executor still spawn bare `npm` and `node` (task 4.4 / 5.4
  resolve `node.exe` plus `npm-cli.js`, and python3). R15.4 has no mapping in
  this task's work.
- The breakaway test's "denied" branch is confounded on this host: the test
  process already runs inside an ambient job that denies breakaway, so the
  test also asserts the helper root is a member of the engine job. The
  spawned branch is what killed the `BREAKAWAY_OK` mutant.
- No CI runs these Windows tests (`cross-platform-ci.yml` only builds Windows
  test binaries with `--no-run`). Unix was not compiled on this host (only the
  MSVC target is installed); Unix-unchanged is by reading the diff, and CI's
  Linux Gate job will compile and run it.
- `check_feature_boundary.py` was not run (no Python on this host).

Task 2.3 stays unchecked. Its Positive and Negative pass on this host for
engine-owned launches, but the D7 crash-window probe is missing, create-in-job
is not used, the R15.3 structured launcher for real callers is open (tasks
4.4 and 5.4), and no CI runs the Windows tests.

## Windows native file identity (task 3.1)

This wave ran on the Windows 11 reference host (`x86_64-pc-windows-msvc`, rustc
1.99.1) against base commit `7d9106c3`. The work is committed together with
this section.

The new code is in `tools/vfa-engine/src/fs_identity.rs`. Changes are in:

- `src/engine/session.rs`
- `src/engine/profile.rs`
- `src/persistence/operation_schema.rs`
- the test-only ingress of `src/catalog/watcher.rs`
- four integration suites

### What was built

- **Identity.** Identity is the volume serial number plus the 128-bit
  identifier from `GetFileInformationByHandleEx(FileIdInfo)`.
  - The 64-bit `BY_HANDLE_FILE_INFORMATION` id is not used, because Microsoft
    says it is not guaranteed unique on ReFS.
  - An all-zero or all-ones identifier is refused. This is a house rule; no
    Microsoft page names those values.
  - The feature `Win32_Storage_FileSystem` was added to windows-sys. Neither
    lock changes, so the Desktop provenance hash needs no re-pin.
- **No-follow open.** Every no-follow open passes
  `FILE_FLAG_OPEN_REPARSE_POINT`, with backup semantics for a directory. It
  then refuses a handle whose `FileAttributeTagInfo` carries
  `FILE_ATTRIBUTE_REPARSE_POINT`, whatever its tag. It also refuses a handle
  that is not on a disk or is the wrong kind. Every handle shares read, write
  and delete.
- **Session.**
  - `SourceIdentity::open` holds a no-follow handle to the checkout root.
  - `verify_current` compares that handle, and the root re-opened no-follow
    by name, with the identity taken at selection. It does this twice: before
    the marker reads and after them.
  - `read_regular_file` opens no-follow.
- **Profile lock.** The open lock handle must be the file its path names, now
  identified no-follow with `FILE_READ_ATTRIBUTES` only. A reparse point or a
  non-file at the name counts as a different file.
- **Journal.**
  - The store and its rollback journal are identified by name and then opened
    no-follow, and the two must be one file.
  - The vetted rollback journal is compared with the current one just before
    playback.
  - A crash-left staging name that is a second link to the store is
    recognized by identity and removed.
- **Tests now run on Windows.** Tests gated to Unix only because identity was
  missing now run on Windows: `session_contracts`, `catalog_session` and the
  watcher overflow test. Still Unix-only: non-UTF-8 names and FIFOs.

Decided interpretation: selecting a checkout through a junction is accepted as
an alias, the same way the Unix tests accept a symlink alias. A link placed
under the root's name after selection is refused
(`windows_link_under_the_root_name_is_refused`). The implementation brief had
said "a junction or symlink root is rejected". The post-selection reading was
chosen to keep the two platforms the same.

### Mutants

These were applied one at a time by the implementer and an independent
reviewer. Each was run with every vfa-engine target and then restored.

| Probe | Result |
| --- | --- |
| Constant identity | killed, 13 tests |
| Reparse point not refused | killed, 1 (`reparse_points_and_wrong_kinds_are_refused_not_followed`) |
| `verify_current` skips both named comparisons | killed, 6 |
| Lock comparison skipped | killed, 1 |
| `is_second_link` always false | killed, 2 |
| `same_sidecar` reduced to a presence check | killed, 1 |
| Held root opened with read access and no share-delete | killed, 6 |
| Share-delete removed from every no-follow open | killed, 4 |
| The call in `recover_hot_journal` reverted to a presence check | **survived**; no deterministic seam sits between vetting and the recheck, and Unix has the same gap |
| Held root with `FILE_READ_ATTRIBUTES` only and no share-delete | **survived**; such a handle does not block the rename on this host, so the flag is defence in depth |
| `FileIdInfo` replaced by the 64-bit index and 32-bit serial | **survived**; on NTFS the two cannot be told apart, and no ReFS volume is available |

### Gates

These were run in a clean git worktree holding exactly this wave's files, at
base `7d9106c3`. Every changed file was byte-compared with the main tree
afterwards, and all were identical.

| Command | Result |
| --- | --- |
| `cargo +1.99.1 fmt --all --check` | exit 0 |
| `cargo +1.99.1 clippy --all-targets --locked -- -D warnings` | exit 0 |
| `cargo +1.99.1 test --locked --no-fail-fast` | exit 0; 1430 passed, 0 failed, 1 ignored, 24 test targets (1372 passed before task 3.1's Windows work); `session_contracts` 24, `catalog_session` 25, `journal_commits` 34, `profile_ownership` 7 |
| `cargo +1.99.1 check --manifest-path ../vfa-engine/Cargo.toml --no-default-features --lib --locked` | exit 0 |
| Desktop gates under the Desktop lock: fmt, check, clippy `--all-targets`, clippy `native_smoke`, test | all exit 0; 16 tests |
| Desktop static contracts: `check_bootstrap.py --documents-only --self-test`, `check_feature_boundary.py --self-test` (WSL python3), `node --test tests/gpui-ci-contracts.test.mjs` | exit 0, exit 0, 60 of 60 passed |
| Linux in WSL Ubuntu 24.04, same toolchain (reviewer) | fmt and clippy exit 0. The vfa-engine test list is 1189 before and after the change. The full suite passes except 3 `export_protocol` tests that need Node, which WSL lacks |
| Stability: the new Windows identity tests | 5 runs, all green, identical counts |

### Residuals

- No CI runs these Windows tests (`cross-platform-ci.yml` builds them with
  `--no-run`).
- **File reparse points are untested.** Refusing a reparse point on a file is
  not exercised on this host. The test process lacks the symlink privilege
  (error 1314), so file-symlink cases are skipped. A junction is stopped
  earlier by the path-level `symlink_metadata` checks that already existed,
  and only the directory-junction case reaches the new refusal directly.
- **Untried volumes.** ReFS, FAT, exFAT and network shares were not tried.
  Microsoft does not document `FileIdInfo` support on the last three, so a
  checkout there may fail to open.
- Any other reparse tag that the engine can see is refused, as a checkout
  root, journal or profile. Correction (2026-12-18): this bullet also named
  cloud-file placeholders. That was false: the cloud files API hides its
  reparse points from every application except sync engines and processes
  whose main image resides under %systemroot%, so the engine does not see or refuse a placeholder (see
  evals/windows-field-notes.md, "Cloud-file placeholders are hidden from the
  engine, not refused").
- `pub mod fs_identity` exists only for the integration tests. It is marked
  `#[doc(hidden)]`.
- Not part of this wave:
  - owner and ACL checks (task 4.1);
  - the journal's parent-directory flush, which has no documented Windows
    equivalent;
  - SafeRoot handle-relative opens (task 3.3, still failing closed).

Task 3.1 stays unchecked.

## Windows helper resolution (task 4.4)

This wave ran on the Windows 11 reference host (`x86_64-pc-windows-msvc`, rustc
1.99.1, Node 24.15.0, npm 11.17.0) against base commit `ed086796`. The work is
committed together with this section.

- New: `tools/vfa-engine/src/engine/helper_runtime.rs`, with unit tests, and
  `tools/vfa-engine/tests/helper_runtime.rs`.
- Changed: `src/engine/mod.rs` and the engine README.
- No dependency or feature change, so neither lock changed.

The API and its scope are in evals/task-4.4.md.

### Host evidence

- Real `node --version` and `node npm-cli.js --version` run through
  `ProgramSpec` and the owned Job launcher.
- `npm run` executes a temp package whose directory name holds a space, an
  accented letter and CJK characters. The child's cwd canonicalizes to that
  directory.
- These script arguments reached the script exactly: `a b`, `q"uote`, `x&y`,
  `%PATH%`, `c^d`, `東京 é` and `--prefix=elsewhere`.
- The independent reviewer also confirmed `""`, `trail\`, `x\"y`, `!PATH!`,
  `a  b` and Ctrl-Z.
- An argument holding LF or CRLF was cut at the line break by `cmd.exe`. Every
  later argument was dropped, with exit 0. Those arguments are now refused.
- Node through the `C:\nvm4w\nodejs` symlink resolves to its canonical path
  and runs.
- npm cannot open `npm-cli.js` by a `\\?\` path (`EISDIR ... lstat 'C:'`). The
  prefix is stripped only when the plain path canonicalizes back to the same
  file.
- On this host python3 resolves to Refused: only the Store stub exists. The
  real-python test prints `SKIP real_python3_runs_when_installed: ...` here.
  In WSL it ran against `/usr/bin/python3`.

### Mutants

Implementer, (a) to (f); each was applied alone and restored with its hash
checked:

| Mutant | Result |
| --- | --- |
| (a) stub check disabled | killed |
| (b) script names accept everything | killed |
| (c) environment unfiltered | killed |
| (d) npm layout order swapped | killed |
| (e) `python.exe` accepted as python3 | killed |
| (f) relative PATH entries accepted | killed |

Independent reviewer, in its own worktree, restored with `cmp`:

| Mutant | Result |
| --- | --- |
| M1 `--` separator dropped | killed |
| M2 explicit setting skips admission | killed |
| M3b secret filter disabled in `helper_environment` | **survived**, equivalent: no allowlisted name matches a secret pattern, so the filter only guards future allowlist edits |
| M4 alias refused only if canonicalize fails | killed |
| M5 cwd ignored | killed |
| M6 verbatim prefix kept | killed |
| M7 leading `-` allowed in script names | killed |
| M8 environment dedupe removed | killed |
| M9 Windows environment names matched case-sensitively | killed |
| M10 `python.exe` explanation dropped | killed |

Two of the reviewer's findings were fixed after review, each with a test that
fails without the fix:

- CR and LF in script arguments are now refused.
- An explicit setting that fails is listed as the one searched candidate.

### Gates

These were run in a clean git worktree holding exactly this wave's files, at
base `ed086796`. The files were byte-compared with the main tree afterwards,
and all were identical.

| Command | Result |
| --- | --- |
| `cargo +1.99.1 fmt --all --check` | exit 0 |
| `cargo +1.99.1 clippy --all-targets --locked -- -D warnings` | exit 0 |
| `cargo +1.99.1 test --locked --no-fail-fast` | exit 0; 1454 passed, 0 failed, 1 ignored (1430 before; 18 integration and 6 unit tests added) |
| `cargo +1.99.1 check --manifest-path ../vfa-engine/Cargo.toml --no-default-features --lib --locked` | exit 0 |
| `helper_runtime` integration target, 5 runs | 18 of 18 each run |
| Desktop gates under the Desktop lock: fmt, check, clippy `--all-targets`, clippy `native_smoke`, test | all exit 0; 16 tests |
| Desktop static contracts: `check_bootstrap.py`, `check_feature_boundary.py` (WSL python3), `node --test tests/gpui-ci-contracts.test.mjs` | exit 0, exit 0, 60 of 60 passed |
| Linux in WSL Ubuntu 24.04, same toolchain (reviewer, before the two fixes) | fmt and clippy exit 0. The `helper_runtime` target ran 9 passed and 8 failed; all 8 failures are the intended `installed Node is required; never skip or install` panic, because WSL has no Node. The unit tests passed 3 of 3 |

### Residuals

- No caller uses the resolver. The TUI's four bare `node`/`npm` spawns and the
  gate executor's bare `npm` are task 5.4 and a TUI follow-up.
- No real Python fixture ran on Windows.
- **Store stub spellings.** The Store stub's 8.3 short-name, trailing-dot and
  junction spellings get past the `Microsoft\WindowsApps` name check. The stub
  is still refused, because canonicalize fails on the App Execution Alias (OS
  error 1920), but it is diagnosed as "not found" rather than "stub".
- **Unverified off Windows.** The node tests have not run off Windows, so npm's
  argument handling under `sh` and the Unix environment allowlist are
  unverified. Linux and macOS CI will run them with Node installed.
- **Tests that need node without running it.** Three tests need node on PATH
  only to build a search value, so they fail on a host without node before
  checking anything. The unit tests cover script-name validation there.
- **Script names.** `npm run env` is an accepted script name. Approving names
  against the package's `scripts` is the caller's job (task 5.4).
- npm's update notifier is not disabled.
- `npm-cli.js` paths longer than MAX_PATH are untested.
- **Unrelated flake.** During the implementer's second full run,
  `governance_contracts::legacy_layout_warning_is_preserved_without_a_second_directory_scan`
  failed once (expected 2 log lines, got 1). It passed on rerun (8 of 8 alone)
  and in both later full runs. It is not touched by this change and is
  recorded as an unexplained flake.

Task 4.4 stays unchecked.

## Local replay of the windows-latest CI jobs

This replay ran on the Windows 11 reference host against commit `ebb9eaa0`, in
a clean worktree. It is not a GitHub run, so no hosted Windows runner was used.

The steps of both Windows jobs in `cross-platform-ci.yml` (`engine-tui` and
`desktop`) were run from Git Bash, as the workflow's `shell: bash` does. The
test steps that the workflow skips on Windows (`if: runner.os == 'Windows'`
builds with `--no-run` only) were also run. The script refused to start on a
non-Windows host, mirroring that `runner.os` condition.

| Step | Toolchain | Result |
| --- | --- | --- |
| Engine + TUI clippy `--all-targets --locked -D warnings` | floating `stable` (rustc 1.100.1), as the workflow uses | exit 0 |
| Engine + TUI `test --locked --no-run` | stable | exit 0 |
| Engine + TUI `test --locked --no-fail-fast` (skipped by the workflow on Windows) | stable | exit 0; 1454 passed, 0 failed, 1 ignored, 25 targets |
| Desktop clippy `--all-targets --locked -D warnings` | pinned 1.99.1 from `rust-toolchain.toml` | exit 0 |
| Desktop `test --locked --no-run` | 1.99.1 | exit 0 |
| Desktop headless `test --locked --no-fail-fast` (skipped by the workflow on Windows) | 1.99.1 | exit 0; 16 passed |

The workflow's header comment says a Windows test run "would be red by
design". That was true when it was written, but it is no longer the case at
`ebb9eaa0`: identity and the Job Object now exist, and SafeRoot (3.3) still
fails closed without failing a test. The workflow itself was not changed, and
hosted Windows runners still only compile the tests.

## Helper wiring: gate executor and TUI (part of task 5.4)

This wave ran on the Windows 11 reference host against base commit `782c4cd1`.
The work is committed together with this section. The independent review was
still running at commit time; its result is recorded in the subsection
"Review of the helper wiring and fixes" below.

### What changed

- `helper_launch` maps a command named exactly `node` or `npm` to a resolved
  `ProgramSpec`. `npm` arguments are passed through unchanged as
  `node <npm-cli.js> <args>`, and CR and LF are refused. Any other command
  returns `None` and keeps the existing bare-name launch.
- `resolve_npm_cli` gains a third candidate: an `npm` entry on PATH whose
  canonical target is `npm-cli.js`. This covers Debian/apt, nvm and Homebrew
  symlinks, so wiring does not regress those Unix hosts.
- `admissible_environment` keeps the existing non-secret environment, minus
  the names `ProgramSpec` cannot carry (for example `ProgramFiles(x86)`).
- `gates::executor::spawn_resolved` is the one launch path for the gate
  executor and all four TUI sites.
  - A helper error fails the gate with exit code `None`, and the output is
    the corrective message. Nothing is started.
  - Waiting, timeouts, output capture and cleanup are unchanged.

### Host evidence

- The real repo gate `npm run validate:model-policy` passed through the default
  `SubprocessRunner` (exit 0). The previous bare spawn of `npm` failed with
  "program not found".
- A `node -p process.cwd()` gate printed the plain path, without the `\\?\`
  prefix, although `ProgramSpec` canonicalizes the working directory.

### Gates

Run by the orchestrator on the main tree:

| Command | Result |
| --- | --- |
| fmt | exit 0 |
| clippy `-D warnings` | exit 0 |
| `test --locked --no-fail-fast` | exit 0; 1466 passed, 0 failed, 1 ignored (1454 before) |
| no-default-features check | exit 0 |
| Desktop check | exit 0 |
| README markdownlint | 0 issues |

The implementer applied six mutants, one at a time, and the tests caught all
six:

- the npm mapping removed;
- the CR/LF check removed;
- a fallback to a bare spawn on error;
- non-identifier environment names kept;
- any PATH `npm` accepted;
- a TUI site reverted.

In WSL (no Node), the node-free tests passed, including the simulated Debian
symlink case. The Node gate tests failed with the intended "installed Node is
required" message.

### Residuals

- Gate commands other than exactly `node`/`npm` still launch by bare name.
- Resolved launches no longer pass non-identifier environment names, and their
  stdin is null where the bare spawn inherited it.
- `python3` is still a PATH prerequisite that the repository scripts call by
  name.
- There are no operator settings for explicit helper paths yet.
- The model-policy and integrity-refresh TUI sites are not individually
  tested.
- The node tests have not run off Windows.

Task 5.4 stays unchecked.

### Review of the helper wiring and fixes

The independent Opus review returned **accept with fixes**. It found no shell
string, no fallback to a bare spawn on error, and no Windows regression. It
reproduced the gate numbers above (after the fixes: 1470 passed, 0 failed, 1 ignored; fmt, clippy, no-default-features and Desktop checks exit 0). In WSL, `vfa-tui` passed 280 of 280 and
`vfa-engine` failed only the 16 tests that need Node. Its findings:

- **Fixed: a missing or non-directory working directory was reported as a
  Node problem.** The message told the operator to install Node, which was
  wrong advice.
  - `spawn_resolved` now checks the working directory before any helper
    resolves. Failures come back as a spawn failure: "failed to spawn: ...
    working directory ...".
  - Covered by `a_missing_working_directory_is_not_blamed_on_node`.
- **Fixed: making a relative working directory absolute was untested.**
  `vfa-tui --workspace .` passes `.`. Covered by
  `a_relative_working_directory_is_resolved_against_the_current_directory`.
- **Fixed: the model-policy apply and integrity-refresh TUI sites were
  untested.** Each now has a test that fails if the site reverts to a bare
  spawn.
- **Fixed: one Windows test could pass without checking anything.** It now
  prints an explicit `SKIP ...: nothing was checked` line.
- **Correction of the record: `SubprocessRunner` has no production caller.**
  "Gate executor wired" above means the library API. The production gate path
  is the TUI's validation-gate launch, through the same `spawn_resolved`.
- **Not changed (nit):** the PATH `npm` candidate does not check that it
  belongs to the resolved Node. When neither layout exists beside the resolved
  node, a link from another Node install on PATH can be paired with it. Trust
  rests on PATH, as it does for node.
- **Not changed (nit):** `ConfiguredSubprocessRunner` still reads the process
  environment and current directory, as the bare launch did.

Probes by the orchestrator: three mutants, each removed with `cmp`-checked
restores, and each caught:

- the working-directory check skipped;
- the relative working directory passed through unchanged;
- the model-policy TUI site reverted to a bare spawn.

## Fable review of the branch (2026-12-18)

Findings confirmed by the Fable review of this branch at `94ab45c8`, with
their disposition. Every fix below was checked by an independent refuting
reviewer and the full gates.

- (a) The CI Gate publish dry-run was red at `10738c87` (run 50360828206,
  E0432). Cause: the workspace dry-run stages vfa-engine in a temporary
  registry under `target/package`, and cargo treats that copy as a registry
  crate. It never rebuilds a registry crate of unchanged name and version,
  and it never re-extracts one already under `$CARGO_HOME/registry/src`. The
  restored cache held such a build from an older commit, which lacked
  `spawn_resolved`. A local replay on this host reproduced it: a dry run at
  `ebb9eaa0` and then at `94ab45c8` failed with the same E0432. Removing only
  `target/package`, or only the extracted copy, still failed. Removing the
  extracted copy and running `cargo clean -p vfa-engine` passed, twice. With
  cargo 1.100 the stale build sat at
  `target/debug/build/vfa-engine/<hash>/out`, beside the path build. Fixed in
  `vfa-tui-ci.yml`: the dry-run step clears both first. No version bump is
  needed.
- (b) Unix shim regression. Routing `node` and `npm` through the resolver
  also changed Unix launches, which rely on PATH lookup and argv[0] (shim
  managers such as asdf, nodenv, mise and Volta). Fixed: `spawn_resolved`
  routes through the resolver only on Windows. On every other OS it uses the
  develop bare-name launch, unchanged. A Node-free Unix test fails if Unix
  routing returns (mutant killed in WSL). This deviates from design D5's
  "for all OSes" until a shim-aware Unix resolution is designed.
- (c) Cloud placeholders were claimed refused, but they are not detected.
  The docs are corrected (evals/windows-field-notes.md, the correction above
  and `tools/vfa-engine/README.md`).
- (d) A held root blocks renaming its ancestors while a `SourceIdentity` is
  alive. The docs are corrected, and the `fs_identity` test now asserts os
  error 5 on an ancestor rename. That assertion was observed on NTFS only;
  ReFS and Dev Drive were not tried.
- (e) Stale rows in the Windows eval records are corrected with dated notes.
- (f) The nested-job test could fail through a VCTIP.EXE started by link.exe
  inside the outer job. Fixed: the helper is compiled before the outer job
  exists. The old shape cannot be caught by a test, because it depends on
  whether a VCTIP instance is already running on the host. The fix removes
  that dependency by construction.
- (g) The `fs_identity` test skipped silently on error 1314. It now prints a
  SKIP line.
- (h) The headers of `cross-platform-ci.yml` (Windows tests "red by design")
  and `native-runner-probe.yml` ("outcome is unknown") are corrected. Only
  comments changed. Windows stays compile-only on purpose because its
  minutes are billed.
- (i) Residual, not fixed: the export-apply junction case passes whether or
  not links are followed on Windows (mutation: `lstatSync` to `statSync`
  still passed). Follow-up (2026-12-19): it cannot be made decisive on this
  host. A junction can only name a directory, and a followed directory is
  refused too (as a non-regular file). The exporter reports every plan
  refusal as the same `PLAN_INVALID: Cannot validate the approved export
  plan.`, so the message does not tell the two apart either: an assertion on
  "symbolic link" failed against the real output and was withdrawn. Only a
  file symbolic link, which needs the privilege this host lacks, would.
- (j) The vfa-desktop README sentence about the bridge and the GPU is
  corrected.
- (k) tasks.md now notes that the Windows `native_smoke` bootstrap and
  bridge runs predate the Desktop lock change. The headless gates did run
  again at the later lock.
- Helper remedies no longer promise an operator setting that does not exist,
  and a rejected working directory is no longer blamed on Node.

## Desktop compiler pin 1.100.1 (2026-12-22)

The Desktop pin in `tools/vfa-desktop/rust-toolchain.toml` moved from 1.99.1 to
1.100.1, with the compiler block of `provenance/toolkit.json`. The owner chose
the bump on 2026-12-21 and authorized the toolchain install (rustup, user
profile only). This section also records two faults of the `master` merge
(`1006d7a7`, 2026-12-21) that were pushed before they were found.

Compiler, from `rustc +1.100.1 -Vv` on the reference host: release 1.100.1,
commit `20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, commit date 2026-11-25,
LLVM 23.1.5, host `x86_64-pc-windows-msvc`. Desktop lock `33e01290…`
(rusqlite 0.44.0 from the merge). `tools/vfa-desktop/Cargo.toml` still
declares `rust-version = "1.99"`: after this change no gate compiles the
Desktop with 1.99, so the 1.99.1 runs recorded before today are the only
evidence for that floor.

### What the merge broke

- **Lock hash drift.** The merge moved the Desktop lock but not
  `lockfile_sha256` in `provenance/toolkit.json`. `check_bootstrap.py` failed
  with "Lock hash drift", locally and in the Desktop static-contracts job. The
  Desktop fmt, clippy and tests had passed before the push; none of them reads
  the provenance file. Fixed in `0b8754f2`.
- **Dev dependencies from `master`.** The merge carried Dependabot's npm-dev
  bump. On the merge commit, CI failed `test:fuzz` (fast-check 5 has no default
  export) and `validate:harness-rules` (`npm pack --json` parsed as a list,
  `KeyError: 0`). `master` fails its own CI at the same commit (`26438f59`).
  The cause of the `npm pack` shape change was not confirmed. `9498a578`
  restores `package.json` and `package-lock.json` to what `develop` holds.
  The local `node_modules` was never reinstalled after the merge, so local
  gates had run on the old packages and could not show either failure.

### Gates on 1.100.1

Run once on the reference host with the working tree of this commit.

| Check | Result |
| --- | --- |
| `cargo +1.100.1 fmt --check` | exit 0 |
| `cargo +1.100.1 check --locked --all-targets` | exit 0 |
| `cargo +1.100.1 clippy --locked --all-targets -- -D warnings` | exit 0, no new lint |
| `cargo +1.100.1 clippy --locked --test native_smoke -- -D warnings` | exit 0 |
| `cargo +1.100.1 test --locked` | exit 0; 102 passed, 0 failed (lib 4, `brand_icon` 3, `bridge` 9, `engine_contracts` 7, `process_contracts` 5, `ui` 74) |
| `check_bootstrap.py --toolchain 1.100.1 --self-test` | PASS: 25 mutants rejected; live compiler, cached archive and normal feature graph match |
| `verify.py --design --tasks` | PASS (structural only) |
| `npm run validate` | exit 0 |
| markdownlint, codespell | 0 issues |

The live half of `check_bootstrap.py` first failed offline: the merged lock
names `sqlite-wasm-rs 0.7.1`, which was not in the local registry cache, and
the check runs `cargo tree --offline --target all`. `cargo fetch --locked`
fixed that.

### Native scenarios on 1.100.1

`cargo +1.100.1 test --locked --test native_smoke -- --scenario <name>
--backend windows`, one run each, evidence in
`%TEMP%\vfa-win-bootstrap-20261222-rust1100`. In-process GPUI input only; no
OS-level input, foreground change or clipboard.

| Scenario | Result |
| --- | --- |
| `bootstrap`, `bridge`, `admission`, `worker_shutdown` | PASS, first run |
| `shell`, `catalog`, `catalog_watch`, `a11y` | PASS, first run |
| `screenshots` | FAIL twice, then PASS (18.9 s of a 60 s budget) |

The two `screenshots` failures were timeouts at the 60 s budget with two of
four views written. Both ran while `npm run validate` was running on the same
host. The same scenario built with 1.99.1 in a separate target directory, also
during `npm run validate`, passed in 58.6 s. With the host idle the 1.100.1
build passed in 18.9 s. The runs of 2026-12-21 on 1.99.1 took about 10 s. So:

- Verified: the scenario passes on 1.100.1, and it fails under host load on
  this host because its budget is wall-clock time.
- Not established: whether 1.100.1 makes it slower. 18.9 s against about 10 s
  is one sample each on different days, and the host was not shown to be
  equally idle.

### Residuals

- These native results are Windows only and bound to this commit's lock and
  provenance hash. Earlier native evidence was taken on 1.99.1 at older locks
  and is not repeated here beyond the nine scenarios above.
- Linux and macOS on 1.100.1 are covered only by CI for this commit
  (`gpui-desktop-ci.yml`, `cross-platform-ci.yml`), which is headless and not
  native acceptance. macOS stays deferred; WSL is not native Linux.
- R13.7 stays UNVERIFIED. No task box changes.
- The engine and TUI keep `rust-version = "1.97"` and are not pinned by this
  file. Their full `cargo test` was not rerun locally after the merge; CI ran
  it at the merge commit `1006d7a7` on Linux, macOS and Windows, and no engine
  or TUI source has changed since.
- The project venv still holds cfn-lint 1.63.0 while
  `tests/requirements-ci.txt` pins 1.64.0 from the merge. Nothing was
  installed; CI installs the pinned version.

## Follow-up runs on 1.100.1 (2026-12-22, later the same day)

Run on the working tree that became `0d986e9c` (engine tests) and
`8073e23a` (Desktop tests and scenario), before the commits were made. One
run of each command, plus the repeated runs listed below, with no other
build known to be running (host load was not recorded), Windows 11 at 150%,
Desktop lock `33e01290...`. Evidence:
`%TEMP%\vfa-win-bootstrap-20261222-b`, not committed. What changed and its
limits are in evals/task-6.3-windows.md, "Windows follow-ups (2026-12-22)".

Correction to "Residuals" above: the engine and TUI suite has now been rerun
locally after the merge. A first run that day, while agents were building on
the same host, gave 1546 passed and 1 failed
(`a_burst_of_catalog_writes_is_a_bounded_number_of_reloads`, 6 reloads
against a bound of 5). That test is replaced; the run below is with the
replacement.

| Gate | Result |
| --- | --- |
| Engine and TUI, in `tools/vfa-tui`: `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --locked --no-fail-fast` | exit 0, 1548 passed, 0 failed, 1 ignored |
| Desktop on 1.100.1: `fmt --check`, `check --locked --all-targets` | exit 0 |
| `clippy --locked --all-targets` and `--test native_smoke`, `-D warnings` | exit 0 |
| `test --locked` | exit 0, 106 passed (`ui` 78) |

| Scenario | Result |
| --- | --- |
| `bootstrap`, `bridge`, `admission`, `worker_shutdown` | PASS (1.0, 0.9, 3.3 and 1.0 s) |
| `shell`, `catalog`, `catalog_watch`, `a11y` | PASS (1.0, 8.3, 2.2 and 2.9 s) |
| `screenshots` (nothing published) | PASS, 12.5 s of a 60 s budget |
| `appearance` (new) | PASS, 8.5 s of a 45 s budget |
| `catalog_watch`, 21 more runs | PASS 21 of 21 |
| `admission`, 20 more runs | PASS 20 of 20 |

- `screenshots` with no known build running: 12.5 s here against 18.9 s that morning and
  about 10 s on 1.99.1 the day before. Whether 1.100.1 makes it slower is
  still not established.
- The `a11y` focus check failed in three agent runs that day (reported),
  once on unchanged code, while other work was running on the host. It also
  passed three times in that period, and passed here. Neither its cause nor
  a link to load is established.
- After these runs `tests/ui/theme.rs` gained, in `62539ced`, a limit on its
  findings table and a sorted comparison. Desktop fmt, `clippy --all-targets` and the four
  theme tests were rerun and pass; a limit of two fails the test, as it
  should. The full Desktop suite and the native scenarios were not rerun for
  that test-only change.
- Windows only. Linux and macOS were not run here; only CI on the commits
  can show them, headless, and no CI result is recorded in this note.
  macOS stays deferred; WSL is not native Linux. R13.7 stays UNVERIFIED. No
  task box changes.

## Second round on 1.100.1 (2026-12-22)

Run on the clean tree at `f8ab1efc`, after the three commits `e0241155`,
`cc516f3d` and `f8ab1efc`, except where a row says otherwise. One run of
each command unless a count is given.
The gates ran on the tree that became `f8ab1efc`, before the commits. The
native scenarios ran with no other build running; host load was not
recorded. Windows 11 at 150%, OS appearance Dark. Evidence:
`%TEMP%\vfa-win-bootstrap-20261222-c`, not committed. What changed and its
limits are in evals/task-6.3-windows.md, "Windows follow-ups, second round
(2026-12-22)".

| Gate | Result |
| --- | --- |
| Desktop on 1.100.1: `fmt --check`, `check --locked --all-targets` | exit 0 |
| `clippy --locked --all-targets`, `--test native_smoke` and `--test performance`, `-D warnings` | exit 0 |
| `test --locked` | exit 0, 108 passed (`ui` 80) |
| `check_bootstrap.py --toolchain 1.100.1 --self-test`, `validate:gpui-ci` | pass |

| Scenario | Result |
| --- | --- |
| `bootstrap`, `bridge`, `admission`, `worker_shutdown` | PASS (0.8, 0.8, 3.0 and 0.8 s) |
| `shell`, `catalog`, `catalog_watch` | PASS (0.9, 7.0 and 2.0 s) |
| `a11y`, 6 runs | FAIL 6 of 6, each on "UIA focus is on the path field" only |
| `a11y` with `src/`, `tests/native_smoke.rs` and the two reader files of `507d7f12` swapped in, 3 runs | FAIL 3 of 3, the same check |
| `screenshots` (nothing published) | PASS, 10.5 s of a 60 s budget |
| `appearance` | PASS, 7.6 s of a 45 s budget |
| `app_launch` (new), 3 runs | PASS 3 of 3 (2.2, 2.2 and 4.4 s of a 75 s budget) |
| `reflow` (new), 3 runs | PASS 3 of 3 (12.2, 11.9 and 12.3 s of a 60 s budget) |
| `a11y`, one later run (13:06), after `6e2d002f`, which changes `tests/performance.rs` only | PASS |
| `performance --scenario fixture` at `6e2d002f`, release | PASS, 11 negative controls refused |
| `performance --scenario startup` at `6e2d002f`, release | PASS, p95 802.8 ms of 5,000 ms, 20 samples |
| `performance --scenario search` at `6e2d002f`, release | PASS, p95 110.3 ms of 250 ms, 100 samples |

- This contradicts the note above that `a11y` "passed here": in this round
  its focus check failed nine times in a row, on the new code and on the
  previous commit's. An implementing agent's runs had failed the same
  check twice, at 11:32 and 11:34, and then passed sixteen times in a row
  at 11:43 to 11:45; one run about twelve minutes after the nine failures
  passed. The cause is not established; see the record named above.
- The performance rows are a measurement on one host, not acceptance. A
  first `fixture` run at `f8ab1efc` failed on a defect the orchestrator's
  own change had introduced; `6e2d002f` fixes it. The first `startup` and
  `search` runs passed too (p95 791.4 and 93.2 ms) but were made on a
  dirty tree and are not cited as clean.
- The engine and the TUI were not touched and their gates were not rerun.
- Windows only. Linux and macOS were not run here; only CI on the commits
  can show them, headless, and no CI result is recorded in this note. The
  `performance` target is not compiled in CI on any platform. macOS stays
  deferred; WSL is not native Linux. R13.7 stays UNVERIFIED. No task box
  changes.
  Note (2026-12-22, fifth round): CI now has steps that lint the
  `performance` target by name, on Linux and on Windows. See "Fifth round
  on 1.100.1 (2026-12-22)".

## Third round on 1.100.1 (2026-12-22)

Run by the orchestrator on the working tree that became the third
round's commits, 13:38 to 14:11 local time, with no other build running;
host load was not recorded. Windows 11 at 150%, OS appearance Dark.
Evidence: `%TEMP%\vfa-win-bootstrap-20261222-d` to `-h` and their
`-mutants` directories, not committed. What changed and its limits are in
evals/task-6.3-windows.md, "Windows follow-ups, third round (2026-12-22)".

| Gate | Result |
| --- | --- |
| Desktop on 1.100.1: `fmt --check`, `check --locked --all-targets` | exit 0 |
| `clippy --locked --all-targets`, `--test native_smoke` and `--test performance`, `-D warnings` | exit 0 |
| `test --locked` | exit 0, 109 passed (`ui` 81) |
| `check_bootstrap.py --toolchain 1.100.1 --self-test`, `validate:gpui-ci` | pass |

| Scenario, one run each on the final tree, 14:09 to 14:10 | Result |
| --- | --- |
| `bootstrap`, `bridge`, `admission`, `worker_shutdown` | PASS (1.1, 0.9, 3.2 and 0.8 s) |
| `shell`, `catalog`, `catalog_watch` | PASS (0.9, 7.0 and 2.2 s) |
| `a11y` | PASS, 2.5 s, foreground yes before and after, nothing under `not_judged` |
| `screenshots` (nothing published) | PASS, 10.4 s of a 60 s budget |
| `appearance` | PASS, 7.2 s of a 45 s budget |
| `app_launch` | PASS, 2.7 s of a 75 s budget |
| `reflow` | PASS, 11.5 s of a 60 s budget |

- On earlier states of the same change, ten more `a11y` runs, four more
  `app_launch` runs and six more `reflow` runs passed, among them a pass
  of all twelve scenarios at 14:00 to 14:02, before the last comment
  edits. Ten mutants were run, each restored afterwards: four of the
  sidebar's brand row, five of the focus judgment and one of the
  command-line limit, plus one run with the reader script in CRLF. One
  brand-row mutant was rerun on the final tree. Three more ran against an
  intermediate focus rule that was withdrawn. Their results are in the
  record named above.
- The `a11y` focus failure of the second round did not recur in this
  round. Its cause is still not established.
- `cargo test`, `check`, `clippy --all-targets`, `clippy --test
  performance` and the two scripts ran before the last change to
  `tests/native_smoke.rs` and to comments in `tests/uia_probe.ps1` and
  `tests/uia_icon_reader.cs`; none of them compiles or reads those files.
  The performance scenarios were not rerun.
- Windows only. Linux and macOS were not run here, and no CI result is
  recorded in this note. macOS stays deferred; WSL is not native Linux.
  R13.7 stays UNVERIFIED. No task box changes.

## Fourth round on 1.100.1 (2026-12-22)

Run by the orchestrator on the working tree that became the fourth
round's commits, 14:44 to 15:27 local time. Read-only review agents were
reading files during part of it; host load was not recorded. Windows 11
at 150%, OS appearance Dark. Evidence: `%TEMP%\vfa-win-bootstrap-20261222-i`
to `-m`, the `-i-mutants`, `-k-mutants` and `-m-mutants` directories and
`%TEMP%\vfa-win-shots-20261222`, not committed. What changed and its
limits are in evals/task-6.3-windows.md, "Owner decisions and fourth
round (2026-12-22)".

| Gate, on the final code | Result |
| --- | --- |
| Desktop on 1.100.1: `fmt --check`, `check --locked --all-targets` | exit 0 |
| `clippy --locked --all-targets`, `--test native_smoke` and `--test performance`, `-D warnings` | exit 0 |
| `test --locked` | exit 0, 110 passed (`ui` 82) |
| `check_bootstrap.py --toolchain 1.100.1 --self-test`, `validate:gpui-ci` | pass |

| Scenario, one run each on the final tree, 15:13 to 15:14 | Result |
| --- | --- |
| `bootstrap`, `bridge`, `admission`, `worker_shutdown` | PASS (0.7, 0.8, 3.0 and 0.8 s) |
| `shell`, `catalog`, `catalog_watch` | PASS (0.9, 7.9 and 2.0 s) |
| `a11y` | FAIL, 2.5 s, on the focus check only; foreground no before and after, GPUI active before and after |
| `screenshots` (published to `static/img/desktop`) | PASS, 11.3 s of a 60 s budget |
| `appearance` | PASS, 8.2 s of a 45 s budget |
| `app_launch` | PASS, 4.2 s of a 75 s budget; foreground no, no keyboard focus reported (recorded, not judged) |
| `reflow` | PASS, 11.8 s of a 60 s budget |

- `a11y` failed ten times out of ten from 15:00 to 15:26, each with the
  foreground answer no: eight runs on the working tree and two on the
  committed tree `98c4bb31`, which had passed at 14:09. The working tree
  was set aside for those two runs and restored, each file compared with
  its copy. An earlier pass of all twelve scenarios in this round, at
  14:59 to 15:01 on a state before the last check changes, had the same
  single failure.
- Eleven mutants were run, each restored afterwards. Five of the colour
  override ran against the two theme tests as committed, at 15:24. Six
  of the brand row ran against `reflow` and the headless sidebar test
  before the review's last edits to `native_smoke.rs`, which changed
  comments and the text of the limits and no check. Four more ran
  against the first version's height check, which was replaced.
- After those last edits the gates and the headless tests were run
  again, and `reflow` and `a11y` once more at 15:26: `reflow` PASS in
  12.0 s, `a11y` FAIL as above.
- The four published images were drawn again by the `screenshots` run
  above, now with the application's Light colours.
- The performance scenarios were not rerun.
- Windows only. Linux and macOS were not run here, and no CI result is
  recorded in this note. macOS stays deferred; WSL is not native Linux.
  R13.7 stays UNVERIFIED. No task box changes.

## Fifth round on 1.100.1 (2026-12-22)

The round's decisions, changes and limits are in
evals/task-6.3-windows.md, "Owner decisions, second set, and fifth round
(2026-12-22)". Changed in commit `4995e8bf`:

- CI lints the `performance` target by name and never runs it: a new step
  in the Linux x64 job of `gpui-desktop-ci.yml`, and a Windows-only step
  in the Desktop job of `cross-platform-ci.yml`. macOS does not lint it.
- `tests/gpui-ci-contracts.test.mjs` pins both steps: 80 tests, 80 pass.
- `LIMITS` in `tests/performance.rs` and the README
  (`tools/vfa-desktop/README.md`) now state the owner's approvals and
  the CI lint; `catalog/asset-integrity.json` was refreshed.
- Local lint on Windows, rustc 1.100.1: `clippy --locked --test
  performance -- -D warnings` exits 0, in both flag orders the workflows
  use.
- The Linux lint of this target had never been run before the push. CI
  on `4995e8bf` ran the new step in the Linux x64 job and the new step
  in the Windows leg of the Desktop job, and both passed. This is lint
  evidence, not a measurement.
- Performance, 17:38 to 17:44 at `92637712`, clean tree, release build,
  evidence `%TEMP%\vfa-win-perf-20261222-ref` (not committed): `fixture`
  PASS; `startup` PASS twice, p95 869.9 ms and 775.1 ms of 5,000 ms;
  `search` PASS twice, p95 133.6 ms and 136.6 ms of 250 ms, with one
  sample of 389.8 ms in the second run. A measurement, not acceptance.
- Focus prototypes, in a scratch worktree at `4995e8bf` that was removed
  afterwards, evidence `%TEMP%\vfa-win-focus-proto-20261222` (not
  committed): `screenshots` PASS three times, once for today's look and
  once for each fix. Nothing of the prototypes is in the tree.
- The owner then chose the second fix, a border on the two buttons. On
  the tree with that change, 17:55 to 17:56, evidence
  `%TEMP%\vfa-win-bootstrap-20261222-p` (not committed): `screenshots`
  PASS with the new focus-line check, publishing the four images again;
  `reflow` PASS; one mutant without the border fails `screenshots`. One
  more `a11y` run at 17:52 failed as before, with the foreground answer
  no. The headless suite passed once on the change (110 tests).
- Windows only. macOS stays deferred; WSL is not native Linux. R13.7 stays
  UNVERIFIED. No task box changes.

## Sixth round on 1.100.1 (2026-12-22)

The three unbuilt native admission scenarios of task 2.6 are built (the
missing-prerequisite one only as a missing executable), the focus line is
read in a drawn Dark frame, new Windows cases cover task 2.1, task 2.4 and
R12.4, and every step of the final gate run passed. This is not acceptance:
no task box changes, and each row touched here stays partial or unverified.
The limits of each item are listed with it.

Windows 11 reference host at 150%, OS appearance Dark, Desktop compiler
1.100.1, not elevated. Delegated agents produced the work, with one
independent refuter per change; the orchestrator read their reports and the
diff, and a gate runner ran the gates.

### A. Native admission (task 2.6)

Built in `tools/vfa-desktop/tests/native_smoke.rs`,
`--scenario admission --backend windows`. These are the increment plan's
root-first-exit, inherited-job and missing-prerequisite scenarios, the last
one only as a missing executable.

A run now has six steps: wait-shutdown, timeout, prelaunch-cancel,
missing-executable, root-first-exit, cancel-shutdown. Then the whole child
runs a second time inside a kill-on-close job that the parent harness owns
(inherited-job), and all six steps must pass again.

What the new cases check:

- missing-executable: a path that never existed is refused by
  `ProgramSpec::resolve` ("executable: NotFound") and never reaches the
  bridge. A copy of the helper deleted after admission is started through
  the bridge and delivers terminal `LaunchFailed`, with every process fact
  null, no streams and no marker file, within the 10 s bound. The same
  engine host then serves the next two steps. This covers only the
  missing-executable reading of "missing prerequisites" in check C5: a
  missing renderer or toolchain is not produced.
- root-first-exit: the helper's job-orphan mode. The child opens both
  processes and sees both alive before it releases the root. Terminal
  `Exited { code: Some(0) }`, no cancel, root reaped, root wait observed,
  descendant cleanup verified. At delivery the OS reports both ended: root
  exit code 0, and descendant exit code equal to the engine's
  `JOB_TERMINATE_EXIT_CODE` (0x56464102), so the descendant was stopped
  through the job.
- inherited-job: the child waits at a stdin gate until the parent has
  assigned it to the job. The parent checks: not in the job before
  assignment, in it at the gate, 1 live member at the gate, a peak of at
  least 2 (3 observed), 0 within 5 s of the child's exit, child exit code
  0, no timeout, and the record's process ID equal to the contained
  child's.

Runs: PASS twice by the implementer (`%TEMP%\vfa-win-bootstrap-20261222-q`
and `-q2`; 6,449 ms and 7,171 ms for both children) and once more by the
gate runner on the later tree
(`%TEMP%\vfa-win-bootstrap-20261222-t-admission`). Measured:
missing-executable elapsed 0.21 to 0.30 ms; root-first-exit release to
delivery 22.8 to 32.9 ms; cancel to terminal 1.96 ms (direct) and 1.70 ms
(nested) in run 1.

Mutants, each FAIL with named checks and restored (`cmp`):

| Mutant | Checks that failed |
| --- | --- |
| The root outlives the descendant | "root-first-exit: descendant_alive_before_release" and "root-first-exit: descendant_os_exit_code", while the engine's own terminal and cleanup flags still looked good |
| The executable exists | eight missing-executable checks |
| The `job.assign` call removed | "inherited-job: child_in_job_at_gate", "inherited-job: active_at_gate" and the peak check |

Limits:

- Step facts are still self-reported by the child. The OS liveness and exit
  codes are asked and recorded by the child.
- There is no independent process census of the first run.
- The nested run's member count is sampled about every 20 ms and does not
  identify processes.
- The child's own `IsProcessInJob` answer was true in both runs (an ambient
  job surrounds the test on this host), so it is a necessary condition only.
- That every engine job is nested follows from the job's no-breakaway limit
  and is not observed per process.
- "0 live members after the child exits" does not test the engine's own
  cleanup, because closing the engine's kill-on-close jobs also empties
  them.
- The non-Windows stub of the new code was not compiled for Linux or macOS
  locally.
- One local Win32 extern block (`OpenProcess`, `WaitForSingleObject`,
  `GetExitCodeProcess`, `GetCurrentProcess`, `IsProcessInJob`); no new
  dependency.

### B. Focus line in a drawn Dark frame

Built in `tools/vfa-desktop/tests/native_smoke.rs`, scenarios `screenshots`
and `appearance`, for the owner's second focus fix. `appearance` now reads
the focus line of both buttons ("choose-checkout", "clear-filters") in a
drawn Dark frame. Until now Dark was known by colour arithmetic only; this
supersedes "Dark by colour arithmetic" wherever the records say it.

Both scenarios also read each button at rest, before Tab, and the parent
judges "<id>: no ring color on its left and top edges at rest". That check
was added after the refuter showed that a border always in the ring colour
would have passed.

Recorded pixels at 150%, as outside / line / inside, identical on the left
and top edges. The ring is [115,115,115] in both modes.

| Mode (scenario), button | At rest | Focused |
| --- | --- | --- |
| Light (`screenshots`), choose-checkout | [229,229,229] [23,23,23] [23,23,23] | [229,229,229] [115,115,115] [23,23,23] |
| Light (`screenshots`), clear-filters | [255,255,255] three times | [255,255,255] [115,115,115] [255,255,255] |
| Dark (`appearance`), choose-checkout | [38,38,38] [250,250,250] [250,250,250] | [38,38,38] [115,115,115] [250,250,250] |
| Dark (`appearance`), clear-filters | [10,10,10] three times | [10,10,10] [115,115,115] [10,10,10] |

Dark contrast, computed from those recorded pixels: the choose-checkout
line is 4.54:1 against the button fill and 3.19:1 against the outside
background; clear-filters is 4.18:1. They equal the earlier arithmetic. The
line is one device pixel wide in the recorded strips; thickness and
contrast are recorded, not judged. The toolkit's soft band is 1.76:1 for
choose-checkout and 1.85:1 for clear-filters, from the same recorded pixels.

Mutants on `src/app.rs`, each restored byte-identical:

| Mutant | Only failing check of `appearance` |
| --- | --- |
| Border removed from choose-checkout | "choose-checkout: the Dark theme's ring color is drawn on its left and top edges when focused" |
| Border removed from clear-filters | the same check for clear-filters |
| clear-filters border always in the ring colour | "clear-filters: no ring color on its left and top edges at rest" |

Final runs by the gate runner: `appearance`, `screenshots` and `reflow`
PASS (`%TEMP%\vfa-win-bootstrap-20261222-t-appearance`, `-t-screenshots`,
`-t-reflow`). The published screenshots were not regenerated.

Limits:

- Only the middle of the left and top edges is read.
- The at-rest check looks only for the ring colour, so a border always
  visible in another colour would pass.
- A pointer over the button fails the check; that fail-closed path was not
  exercised.
- This is GPUI's own frame, not the compositor's output.
- Dark is the OS's own mode here. The path that sets Dark in process on a
  Light host was not run.
- The two at-rest mutants were not run against `screenshots`.

### C. Engine process cases (task 2.1, R12.3)

Built in `tools/vfa-engine/tests/support/process_cases.rs`, shared by
`tools/vfa-engine/tests/process_contracts.rs` and
`tools/vfa-desktop/tests/process_contracts.rs`.

- `windows_unpaired_surrogate_executable_launches_but_json_fails`: the
  helper copied as `native-executable-<0xD800>.exe` keeps its exact native
  path in `ProgramSpec` and launches (exit 37, empty output), and `to_json`
  refuses it as `Unrepresentable` for the executable. A name with the
  surrogate after ".exe" is refused as `NotExecutable`. This closes "An
  unpaired-surrogate executable name is not covered".
- `windows_drive_relative_paths_are_refused`: `C:..\..\name` spellings of
  the real helper and working directory, which Windows itself resolves to
  the real objects, are refused by `ProgramSpec::resolve` with
  `RelativePath` for the matching field.
- `windows_unc_paths_keep_their_identity_and_launch`:
  `\\localhost\C$\...` as the executable, as the working directory and as
  both is admitted. The stored path stays UNC in canonical verbatim form
  (`\\?\UNC\...`), not the caller's spelling; JSON carries it unchanged;
  the std `Command`'s `get_program` and `get_current_dir` are the UNC
  forms; the launch exits 0 and the file the child writes is found through
  the drive-letter path. It skips only when the helper is not on a
  drive-letter path or the share root is unreachable; a path below a
  reachable root that does not exist fails the test (probed).

The last two close "Unverified: drive-relative and UNC forms in the
ProgramSpec launch itself" for the local administrative share and the
current drive only.

Nine mutants (test subjects and, in a scratch copy, engine lines) each
failed the matching assertion.

Limits:

- The cases launch through `ProgramSpec::command()` and std, not through
  the suspended Job launcher.
- No second drive, no remote server or real network share, and no rooted
  path without a drive letter.
- libtest has no skipped status, so a skipped case counts as passed and the
  SKIP line on the real stderr is the only signal. No SKIP was printed on
  this host.

### D. Abandoned pipe on Windows (task 2.4)

Built in `tools/vfa-engine/tests/process_contracts.rs`,
`windows_pipes_held_outside_the_job_are_abandoned_and_unverified`. This
closes "the abandoned-pipe path is untested on Windows".

No process can leave the engine's job, so the test process itself holds
copies of the root's stdout and stderr write ends, made with one unsafe
`DuplicateHandle` block in test code (authorized by the orchestrator; no
dependency change; the helper's root record now also prints its two handle
values).

- Held run: stop reason `Timeout`, neither pipe reports EOF,
  `descendant_cleanup_verified` false, `io_error` None, root reaped, root
  and descendant both gone, elapsed at least the timeout plus the stop
  grace.
- Control in the same test (copies closed before the timeout): both EOF,
  verified true.

Expected values come from the engine contract
(`tools/vfa-engine/src/subprocess/bounded.rs` and the engine README), and
the observation agreed.

One instrumented run while the timeout was 5 s: control 5.14 s, held 7.06 s
(5 s plus the 2 s grace). The orchestrator then raised the test's timeout to
10 s for loaded hosts and added an assertion that the root is still alive
before its handles are copied.

Mutants: with the copies dropped before the wait, the EOF assertion fails;
with that assertion also removed, the "cleanup unverified" assertion fails
alone.

Limits:

- The holder is the test process, not an escaped process.
- Both pipes are always held together, so a single held pipe is not
  covered. By reading, a mutant of the engine's verdict expression from
  "not both done" to "neither done" would survive.
- The elapsed lower bound includes launch time.
- One host.

### E. Startup diagnostic on Windows (task 1.4, R12.4)

Built in `tools/vfa-desktop/tests/startup.rs`, test
`non_interactive_window_station_is_a_startup_diagnostic_not_a_headless_run`,
with a change in `tools/vfa-desktop/src/lib.rs`. It is the first Windows
case for R12.4.

The test creates an unnamed, non-interactive window station and one desktop
on it (no administrator rights; the test process's own station is switched
only for the `CreateDesktopW` call and restored at once; no desktop switch)
and starts the built `vfa-desktop.exe` there with `CreateProcessW` and
`STARTUPINFOW.lpDesktop`.

Result: the application exits by itself with code 1, and its stderr is
"Cannot open the native desktop window: cannot open windows while headless.
The Desktop needs an interactive Windows desktop session with a working
display." Start to exit was 127.9 ms and 128.5 ms, and 2.03 s on the first
run after a rebuild. No visible top-level window of that process was seen on
the test's own desktop (polled about every 20 ms by process ID).

Product change: on Windows only, `run()` in `src/lib.rs` appends the
sentence "The Desktop needs an interactive Windows desktop session with a
working display." to every window-open failure. It is tested for the
headless cause only; the Linux and macOS texts are unchanged.

Mutants, each FAIL and restored:

| Mutant | Failure |
| --- | --- |
| `run()` drops the stored window error | exit code 0 instead of 1 |
| The guidance sentence removed | the stderr assertion |
| The child started without the named desktop | "the child opened a window on this desktop, so it is not on the new station" |

Finding: switching the test process's station around
`std::process::Command::spawn` did not place the child on the new station;
it opened its window on the interactive desktop (seen once, on the first
version of the test, which killed it). Hence `CreateProcessW` with
`lpDesktop`.

Control: in three development runs the same launch on the test's own desktop
opened a window (seen after 848.2, 516.5 and 577.2 ms) and wrote nothing to
stderr. The orchestrator then removed the control from the committed test:
it opens a real application window that can take the focus (the owner's
ruling forbids touching the foreground) and would have opened a native
window in the ordinary, blocking Windows CI job. The committed test
therefore has no control and shows no window.

During development, windows of the launched application appeared briefly on
the interactive desktop (the three control runs, the first version of the
test and one mutant). Each was a child that the test started and killed. No
input was sent and no window was brought forward by test code; whether a
window took the focus was not observed.

If Windows refuses the station, the test writes a SKIP line to the process's
real stderr and still counts as passed (path not exercised).

Still UNVERIFIED for R12.4 on Windows:

- A DirectX/DXGI device creation failure. By reading the pinned toolkit
  source, GPUI panics there before the Desktop's code runs; this was not
  produced.
- No monitor, and renderer creation failure.
- The test has not yet been observed on a hosted CI runner, where the
  ordinary Desktop job will run it.

Context7 (the repository's rule for library API claims): std `Command`
`get_program`/`get_current_dir` are corroborated; the `DuplicateHandle` and
`OpenProcess` parameter shapes are corroborated from the `windows` crate's
documentation (the engine uses `windows-sys`). GPUI's headless start on a
non-interactive window station is uncorroborated by Context7 (it has no
index for 0.3.12 and served 0.3.4, without such a snippet) and rests on the
pinned source and this run.

### F. Review and gates

One independent refuter per change, one pass. Findings applied once: the
at-rest reading (B); the UNC skip narrowed to the share root; honest wording
of the skip helper; the spelling handed to the OS asserted; SKIP lines
written to the real stderr; the startup control removed; README
contradictions about the desktop session and the nested jobs corrected; the
abandoned-pipe timeout raised to 10 s and the root pinned before
duplication. Not applied, recorded as limits: a single-held-pipe run; a
title check on windows.

Gate runner on the tree before the orchestrator's last small edits:

- Desktop `fmt`, `check` and the three `clippy` gates exit 0.
- Desktop headless tests: 114 passed, 0 failed (lib 4, `brand_icon` 3,
  `bridge` 9, `engine_contracts` 7, `process_contracts` 8, `startup` 1,
  `ui` 82).
- Engine and TUI `cargo test`: 1,552 passed, 0 failed, 1 ignored.
- Native `admission`, `appearance`, `screenshots` and `reflow` PASS on one
  binary.
- markdownlint 0 issues; both lock files, `src/app.rs` and
  `tools/vfa-engine/src` unchanged.

The last edits after that touched `tests/startup.rs`, a comment in
`src/lib.rs`, README text and the engine test files, not `native_smoke.rs`.
The affected gates were then run once more. Final gate run: all steps
passed, each run once.

| Final gate run step | Result |
| --- | --- |
| Desktop on 1.100.1: `fmt --check` | exit 0 |
| Desktop `clippy --locked --all-targets -- -D warnings` | exit 0 |
| Desktop `test --locked --test startup -- --nocapture` | exit 0, 1 passed; exit code 1 of the child after 1.97 s with the stderr quoted in E; no SKIP line |
| Desktop `test --locked --test process_contracts` | exit 0, 8 passed; no SKIP line seen |
| `tools/vfa-tui`: `fmt --all --check`, `clippy --all-targets -- -D warnings` | exit 0 |
| `test --locked -p vfa-engine --test process_contracts` | exit 0, 23 passed; no SKIP line seen |
| `markdownlint-cli2` on `tools/vfa-desktop/README.md` | 0 issues |
| `git diff --quiet` on both lock files, `src/app.rs` and `tools/vfa-engine/src` | unchanged |

The two `process_contracts` runs were without `--nocapture`, so output from
passing tests was not shown. The diff at that point was 8 files, all under
`tools/`.

Not run this round: the `a11y` scenario (it failed on the foreground check
eleven times in a row earlier the same day; nothing changed that), the
performance scenarios, and `npm run validate` (no hashed path changed).

Nothing in tasks.md is checked off. R13.7, clipboard, IME, the folder
dialog, native 200%, a live OS appearance change, R14 acceptance and macOS
and Linux native work stay as recorded.
