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
