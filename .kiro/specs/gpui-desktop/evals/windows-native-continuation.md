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
