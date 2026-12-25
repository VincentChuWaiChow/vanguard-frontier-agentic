# vfa-engine

Presentation-free engine behind the Vanguard Frontier Agentic clients: catalog
loading, policy, federation, search, gates, persistence, subprocess supervision
and headless reporting. It was extracted from `vfa-tui` so the terminal client
and the GPUI desktop client share one implementation. It has no terminal or
windowing dependency.

## Consumers

- [`vfa-tui`](../vfa-tui/README.md) — the terminal client. It re-exports the
  engine modules under their old paths and enables the `report-cache` feature.
- [`vfa-desktop`](../vfa-desktop/README.md) — the GPUI desktop client. It
  depends on this crate with `default-features = false`.

## Version policy

The first release, `0.1.0`, is published by hand from reviewed, merged `develop`
after `cargo publish --dry-run`; the stable release-plz flow on `master` is
unchanged. The engine carries no prerelease tag, so `vfa-tui` never depends on a
prerelease; `vfa-desktop` alone is versioned `0.1.0-alpha.N`.

The crate is 0.x. release-plz `semver_check` detects API-breaking changes
against the last crates.io release and bumps the minor version (0.x) instead of
the patch; it does not block the release, and the first release has no baseline.
Consumers use caret requirements, so they pick up compatible 0.x patch releases
and adopt a breaking minor release deliberately.

### Releasing and vfa-desktop

`tools/vfa-desktop` is outside the workspace, so release-plz does not update it.
After release-plz bumps the engine version, the same release PR must also:

1. set `vfa-engine`'s `version` in `tools/vfa-desktop/Cargo.toml` to the new version
   (`tests/check_bootstrap.py` requires them equal);
2. change the `vfa-engine` `version` line in `tools/vfa-desktop/Cargo.lock` to
   match and confirm it with `cargo metadata --locked` (`cargo update -p vfa-engine`
   also re-resolves unrelated dependency edges);
3. refresh the lockfile hash in `tools/vfa-desktop/provenance/toolkit.json`.

Otherwise the Desktop `--locked` CI jobs fail on that PR, as intended.

## Features

| Feature | Default | Effect |
| --- | --- | --- |
| `report-cache` | off | Writes the legacy CLI report cache (coverage and drift rows) into the SQLite index. Only the `vfa-tui` terminal adapter enables it. |

## Requirements

- Rust 1.97 or newer (`rust-version` in `Cargo.toml`).
- License: MIT OR Apache-2.0.

## Build and test

This crate and `vfa-tui` share the workspace rooted at `tools`, which keeps
the single `Cargo.lock` and `target/` directory. From a crate's own directory,
`cargo test` skips the other crate's tests. Plain cargo commands run from
`tools` cover both crates:

```bash
cd tools
cargo fmt --all --check        # --all, matching CI
cargo clippy --all-targets -- -D warnings
cargo test
```

## Platform status

Evidence levels differ per platform; none of the rows below is native
acceptance.

| Platform | Evidence |
| --- | --- |
| Linux x86_64 | CI builds, lints and tests (`vfa-tui-ci.yml`). |
| macOS (`macos-latest` runner) | CI builds, lints and tests (`cross-platform-ci.yml`): compile and headless-test evidence only. |
| Windows (`windows-latest` runner) | CI builds, lints and tests (`cross-platform-ci.yml`, since `a3579495`): compile and headless-test evidence only. The gaps below were found on a local Windows host. |

## Known Windows limitations

Paths are relative to `tools/vfa-engine`.

- Integrity verification of a safe root runs on Windows since 2026-12-19
  (`src/engine/findings.rs`, spec task 3.3). Each path component is opened
  relative to the handle held for its parent with `NtCreateFile`
  (`RootDirectory`), the counterpart of `openat`, with
  `FILE_OPEN_REPARSE_POINT`, and any reparse point or wrong kind is refused.
  A file whose data is not stored locally (offline or recall attributes) is
  Unavailable. Limits, observed on NTFS on the reference host only:
  - A manifest name that differs from the on-disk name only by letter case
    opens that file and can report Pass; Unix reports it Missing. Whether an
    8.3 short name also matches was not tried.
  - Dropping the per-file root-identity recheck is caught by no test: reads
    are already relative to the held root.
  - The account holds the bypass-traverse privilege, so a directory with no
    traverse grant was not tried.
- Native file identity on Windows is the volume serial number plus the 128-bit
  file identifier from `GetFileInformationByHandleEx(FileIdInfo)`
  (`src/fs_identity.rs`). Each no-follow open refuses a visible reparse point
  of any tag (symbolic link, junction or other) and shares delete, so a held
  handle does not block a rename or delete of the object itself. A selected
  checkout keeps such a handle to its root, and revalidation compares that
  handle and the root re-opened by name with the identity taken at selection
  (`src/engine/session.rs`). File systems may reuse identifiers, so an equal
  identity means the same object as observed, not that nothing changed in
  between. Microsoft's pages name ReFS among the supported file systems and
  NTFS works on the Windows reference host; support on other file systems
  (FAT, exFAT, network shares) is not documented, and a checkout there may
  fail to open rather than fall back. An all-zero or all-ones identifier is
  refused as a house rule; no Microsoft page names those values.
- The held checkout root handle blocks renaming any ancestor directory of the
  checkout (observed on the reference host: os error 5, access denied) for as
  long as it is open. Renaming or deleting the root itself still works. The
  handle lives as long as any clone of the selected source identity: the
  current snapshot and every retained context tag. Unix has no such effect.
- Cloud-file placeholders (files or folders kept online only, such as
  OneDrive's) are not detected. Microsoft's "Build a Cloud Sync Engine that
  Supports Placeholder Files" (section "Compatibility with applications that
  use reparse points") states that the cloud files API hides its reparse
  points from every application except sync engines and processes whose main
  image resides under `%systemroot%`, and a probe on the reference host saw no
  reparse attribute and tag 0 on such a placeholder. A checkout or profile
  inside such a folder is therefore treated as ordinary files and directories,
  not refused, and reading a placeholder file's bytes (`read_regular_file`)
  can trigger a cloud recall (not run).
- Engine-owned launches (`SubprocessExecutor::spawn`, `spawn_spec`,
  `spawn_bounded`, `spawn_bounded_redacted`) start suspended, are assigned to
  a kill-on-close Job Object that refuses breakaway, and only then run
  (`src/subprocess/windows.rs`; spec task 2.3). What that covers:
  - An explicit `SubprocessHandle::cancel()` terminates the job and returns
    `Err` unless the root is reaped and the job is observed empty within
    `JOB_EMPTY_BOUND`. A bounded stop or timeout (`spawn_bounded`) terminates
    the job and reports a job that is not observed empty as `io_error` with
    `IoOperation::JobDrain`, not as an `Err`. The production callers (the gate
    executor and the TUI's cancel actions) log a cancel error with
    `tracing::warn!` and carry on; `SubprocessHandle::check_timeout()` logs
    its cancel error the same way.
  - A root that exits on its own, first, is checked against the job too. A
    bounded completion and `SubprocessHandle::wait()` terminate any descendant
    still in the job and then require the job observed empty within
    `JOB_EMPTY_BOUND`. The bounded path reports a failure as `io_error`
    (`JobStop` or `JobDrain`); `wait()` returns `Err`. On Windows
    `OutputCompletion::descendant_cleanup_verified` is `true` only when the
    root was reaped, every job stop succeeded, the job was observed empty,
    and neither pipe was abandoned without EOF (a holder outside the job);
    on Unix it stays `false`.
  - "Observed empty" means two things within the bound: the job's accounting
    counts no active process, and every member pinned (opened by pid and
    confirmed in the job) just before a job stop or on any poll of the
    observation is signalled. The count alone reaches 0 slightly before a
    terminated member's process object is signalled. Residual: a member that
    leaves the accounting before the first pin, or is created and exits
    between two polls (about 10 ms apart), is seen only through the count.
  - The TUI's tick loop (`tools/vfa-tui/src/app.rs`) hands each finished
    handle to a detached `wait()` and each timed-out handle to a detached
    `cancel()`, and logs a cleanup error with `tracing::warn!`. The remaining
    unobserved paths are:
    - the TUI's fallback when no async runtime is running (a synchronous
      caller such as a unit test), which logs and drops the handle;
    - a detached TUI cleanup task still running when the TUI quits and its
      runtime shuts down, which drops the handle mid-cleanup;
    - a caller that drops a handle without `wait()` or `cancel()`
      (`try_poll_exit()` looks at the root alone, so the job's kill-on-close
      is left to stop the survivors, which nothing observes);
    - `SubprocessHandle::check_timeout()` after a failed cancel, which is
      logged and then marks the handle finished;
    - the early returns in `SubprocessExecutor::spawn_command`
      (`src/subprocess/executor.rs`) and in `bounded::spawn_mode` for pipes
      that are unavailable. Neither is reachable in practice, since both
      pipes are always requested.
  - `signal::graceful_kill` called on its own still kills only the direct
    child.
  - On Windows a `spawn_bounded` timeout kills a pipe-holding descendant, so
    stdout reaches EOF and an export whose protocol is complete is still
    reported with `stop_reason` `Timeout`. Whether that result is acceptable
    is task 2.4's decision.
- Residual limits of that containment:
  - The child is created first and assigned to the job second. If the engine
    dies in that window, a suspended child that never ran is left orphaned.
    Creating the child inside the job (`PROC_THREAD_ATTRIBUTE_JOB_LIST`) needs
    std's `spawn_with_attributes`, which is nightly-only.
  - A process created outside the job, for example by a service acting for
    the child, is not reached.
  - Under a foreign job that forbids nesting, assignment fails and the launch
    fails closed: the suspended child is terminated and reaped.
- The data root's ACL is not necessarily private: on the reference host
  `%LOCALAPPDATA%` also grants read and execute to a local group that
  another tool created, so its two accounts could read a profile there
  (2026-12-19). Every profile directory the engine creates therefore gets its
  own protected ACL with one entry for the current user, and files inside
  inherit only that entry. An existing profile is refused unless the token
  user owns it and every access-allowed entry names only that user (deny
  entries may stay): the root, whose DACL must also be protected, the lock,
  and the journal and its rollback journal. A refusal changes no ACL and no
  data, and nothing is migrated. Limits: the owner check is untested here (a
  non-elevated token cannot give a file another owner); in an elevated
  administrator session new files may be owned by Administrators, so the
  engine would refuse its own lock or journal; no code opens
  `preferences.json` yet, so nothing checks it at run time. Identity is
  checked: the profile lock's open handle must be the file its path names
  (`src/engine/profile.rs`). The journal and its rollback journal are opened
  no-follow, refusing any reparse point, and each handle must be the file its
  name identified. The rollback journal is compared with its vetted handle
  again just before playback; SQLite then opens it by name itself, as on Unix
  (`src/persistence/operation_schema.rs`).
- Only `.exe` programs are admitted. `.cmd` and `.bat` shims such as `npm.cmd`
  are rejected by design (`src/subprocess/program.rs`). Instead, the helper
  resolver (`src/engine/helper_runtime.rs`) finds `node.exe` and npm's own
  `npm-cli.js`, and on Windows `gates::executor::spawn_resolved` launches a
  `node` or `npm` command as the resolved `node`, or
  `node npm-cli.js <args...>` with the arguments unchanged. The gate
  executor's `SubprocessRunner` and the TUI's export, model policy,
  asset-integrity refresh and validation gate actions
  (`../vfa-tui/src/app.rs`) all launch through it, so they no longer depend
  on Windows resolving a bare `npm`. A missing Node or `npm-cli.js` fails the
  launch with the resolver's corrective message and starts nothing.
  Residuals:
  - The resolver routing is Windows-only. On every other OS
    `spawn_resolved` keeps the bare-name `node` and `npm` launch it had before
    the resolver existed, because Node shim managers (asdf, nodenv, mise,
    Volta) depend on PATH lookup and on argv[0]: launching the canonical file
    behind a multi-call shim loses its name, and an `npm` shim script is not a
    link to `npm-cli.js`. This deviates from design D5's "for all OSes" until
    a shim-aware Unix resolution is designed. The resolver library itself
    (`helper_launch`, `resolve_node`, `resolve_npm_cli`) is unchanged and
    still tested on every OS.
  - A custom gate command other than exactly `node` or `npm` (including
    `node.exe`, `npm.cmd` or a path) still launches by bare name.
  - Resolved launches keep only environment names a `ProgramSpec` admits
    (`admissible_environment`), so variables such as `ProgramFiles(x86)` no
    longer reach the scripts they start; their stdin is null.
  - `python3`, which several repository scripts call by name, stays a
    prerequisite on PATH that nothing resolves for them; on a host without a
    real Python 3 those scripts fail as before.
  - Only the default settings are used: there is no operator setting for the
    explicit Node or `npm-cli.js` paths yet.
- There is no parent-directory flush after a new journal is published
  (`src/persistence/operation_schema.rs`). The `FlushFileBuffers`
  documentation says nothing about directory handles or directory entries, so
  no such durability is claimed. A crash-left staging name that is a second
  link to the store is recognized by identity and removed, as on Unix.
