# Windows field notes: what held on a real host (2026-12-18)

Hands-on lessons from running `vfa-engine`, `vfa-tui` and `vfa-desktop`
natively on the Windows 11 reference host (build 10.0.26300, x64, NTFS,
rustc 1.99.1, MSVC target). Each entry says what we expected (often from
documentation), what the host actually did, and how the code now handles it.
Documentation describes the API; only a run shows the behaviour. Where an
entry rests on a single host it says so: it is an observation, not a
guarantee for every Windows machine.

Evidence for each entry lives in `evals/windows-native-continuation.md` unless
another file is named. Paths are relative to the repository root.

## The host and its tools

- **Python is not really there.** `python3` and `python` on Windows are the
  Microsoft Store App Execution Alias stubs, which fail instead of running.
  Every Python gate (`check_bootstrap.py`, `check_feature_boundary.py`,
  `verify.py`, `tests/validate-asset-integrity.py`) was run through WSL
  (Ubuntu 24.04). WSL in turn has no Node, so `npm run validate` cannot run in
  full in either environment. Plan for that split, and say which gate ran
  where.
- **Two Rust toolchains.** The project pins 1.99.1; the `rustc` on `PATH` was
  1.100.1. Use `cargo +1.99.1` and put `%USERPROFILE%\.cargo\bin` first on
  `PATH` in each PowerShell session.
- **Shell traps.** Git Bash rewrites `/mnt/c/...` arguments, so call `wsl`
  from PowerShell. In PowerShell, a bash `$?` inside double quotes is expanded
  by PowerShell first: use single quotes or `$LASTEXITCODE`. A here-string
  piped to `git commit -F -` was taken as a pathspec; write the message to a
  file and use `git commit -F <file>`.
- **No `sleep`.** Tests that need a long-running child use `ping -n 30
  127.0.0.1` on Windows and `sleep 30` elsewhere.

## CI does not see Windows behaviour

- `cross-platform-ci.yml` builds the Windows test binaries with `--no-run`.
  Every Windows regression in this file was invisible to CI and found only by
  running locally. A green CI run says nothing about Windows behaviour.
- **Run the neighbours, not just the target.** Two misses this week came from
  running only the tests next to the change: task 2.3 broke two
  `output_budget` tests that were not run, and a one-line `Cargo.lock` change
  broke the Desktop static contract (`provenance/toolkit.json`
  `lockfile_sha256`), which only a Python script checks. After any change to
  `tools/vfa-engine`, run the whole workspace suite and the Desktop static
  contracts (`check_bootstrap.py --documents-only --self-test`,
  `check_feature_boundary.py --self-test`, `node --test
  tests/gpui-ci-contracts.test.mjs`).
- **A Desktop lock change needs a provenance re-pin.** Any dependency change
  in the engine graph changes `tools/vfa-desktop/Cargo.lock`, which must be
  re-pinned in `tools/vfa-desktop/provenance/toolkit.json` (precedents:
  c15c5515, c3400978). Cargo features do not change a lock; new crates do.

- **A CRLF checkout changes the evidence hashes (2026-12-19).** The repository
  has no `.gitattributes`, and this host's Git defaults to
  `core.autocrlf=input`, so checkouts here are LF. A scratch clone with
  `core.autocrlf=true` checked out the Desktop `Cargo.lock`, `src/lib.rs`,
  `src/engine_bridge.rs` and `provenance/toolkit.json` with CRLF. All four
  hashed differently from their LF blobs, and `native_smoke` embeds exactly
  those bytes. Cargo accepted the CRLF lock under `--locked` and did not
  rewrite it, so nothing fails; only the recorded hashes drift.

## Files and directories

- **A directory opens only with backup semantics.** `CreateFileW` refuses a
  directory without `FILE_FLAG_BACKUP_SEMANTICS`, so the catalog loader failed
  with "Access is denied" before its own "not a regular file" check could run.
  The loader now sets the flag on Windows.
- **An open handle blocks renaming its ancestors.** notify's Windows backend
  keeps one directory handle per watched root, and Windows refuses to rename
  a directory while a handle is open anywhere below it. The catalog watch
  therefore locked the workspace that held it. The watcher now gives a nested root no watch of its own when
  a containing recursive watch covers it under the same spelling. Production
  callers still pass no workspace roots, so the checkout root stays pinned
  while the watcher runs.
- **Sharing delete matters for the handle's own object.** A handle the engine
  holds on a root (session identity) must share read, write and delete, or
  the user cannot rename or delete that root while the engine runs.
- **Paths are not spellings.** `canonicalize` returns `\\?\` verbatim paths,
  NTFS is case-insensitive, and Windows can report an 8.3 short name. Code
  that compares path text (the watcher's `classify_path`) must compare the
  spelling it will actually receive, not an equivalent one.
- **`/tmp` is not a temp directory.** It resolves to `<drive>:\tmp`, which
  usually does not exist. Use `std::env::temp_dir()`.
- **A Windows path is not a TOML basic string.** `C:\Users\...` contains `\U`,
  a TOML escape. Encode paths through the `toml` crate.
- **The argument validator rejected every backslash**, so no native path
  could be an export target. Paths now go through `validate_path_argument`,
  which admits `\` on Windows only. `(`, `)`, `&` and `?` stay rejected, so
  `C:\Program Files (x86)\...` and `\\?\` paths are refused.
- **Byte-range locks deny reads through a second handle.** The profile lock
  test could read the lock bytes only after release. This is the lock working,
  not a weaker lock.
- **Symlinks need a privilege; junctions do not.** The test process on this
  host lacks `SeCreateSymbolicLinkPrivilege`, so file-link test cases are
  skipped and say so. Directory cases use junctions (`cmd /C mklink /J`),
  which need no privilege. Tests must probe for the privilege and report a
  skip, never a pass.
- **POSIX modes do not exist.** Node on win32 reports only the read-only bit,
  so the exporter suites compare "writable" or "read-only" on win32, and the
  never-widen rule (D6/A9) has no Windows counterpart yet.
- **File identity (task 3.1).** The 128-bit `FILE_ID_INFO` from
  `GetFileInformationByHandleEx(FileIdInfo)` is used, because Microsoft says
  the 64-bit `BY_HANDLE_FILE_INFORMATION` id is not guaranteed unique on ReFS.
  Two documentation gaps were settled by running: the `FILE_ID_INFO` page
  lists its minimum client as "None supported", yet the call works on this
  Windows 11 client; and no page states the access right it needs, while a
  test shows `FILE_READ_ATTRIBUTES` is enough on NTFS. Both are observations
  on this host, not documented guarantees.
- **On NTFS the 64-bit id cannot be told from the 128-bit one.** A mutant
  that swapped `FileIdInfo` for the `BY_HANDLE` index and 32-bit serial
  passed every test: on NTFS the 64-bit index is unique and the serial is
  constant per volume. Only a ReFS volume could catch it, and making one needs
  admin rights. The choice rests on Microsoft's ReFS statement, not on a test.
- **A `FILE_READ_ATTRIBUTES` handle does not block a rename, even without
  share-delete.** A held root opened with that right alone and share read and
  write only still let the test rename the root. With read access added, the
  same missing share flag fails six tests. So the share-delete flag on the
  held root is defence in depth today; it becomes decisive the moment the
  access is widened.
- **The old `symlink_metadata` gates catch a junction first.** With only
  junctions available (no symlink privilege), a linked journal, sidecar or
  marker is refused by the path-level `is_file`/`is_symlink` checks that
  ran before the new no-follow open. Those tests would also pass without the
  new refusal; only the directory-junction case in `fs_identity` exercises
  it directly. A file reparse point that needs no privilege would close that
  gap; none is used yet.
- **Selecting a checkout through a junction is an alias, not an attack.**
  `canonicalize` resolves the junction at selection and the identity is the
  target's, as a Unix symlink alias is. What is refused is a link put under
  the root's name after selection: the root re-opened by name is then a
  reparse point, or another object than the held handle.
- **Cloud-file placeholders are hidden from the engine, not refused.**
  Correction (2026-12-18): this bullet used to say placeholders carry
  `FILE_ATTRIBUTE_REPARSE_POINT` and that the engine refuses them. That was
  false. Microsoft Learn, "Build a Cloud Sync Engine that Supports Placeholder
  Files", section "Compatibility with applications that use reparse points",
  says the cloud files API always hides its reparse points from all
  applications except sync engines and processes whose main image resides
  under `%systemroot%`. A probe on the reference host showed OneDrive
  placeholders with no `FILE_ATTRIBUTE_REPARSE_POINT` and tag 0 through an
  engine-style open, while `fsutil` (under System32) does see the tags
  `0x9000601a` and `0x9000401a`. So the engine neither sees nor refuses a
  placeholder, and the no-follow refusal does not apply to one. Reading a
  placeholder's bytes may trigger a recall from the cloud; that was not run.
  This checkout and its parent folders carry no reparse attribute on this host.
- **A held directory handle blocks renaming its ancestors, not itself.** A
  handle opened on a directory with `FILE_READ_ATTRIBUTES` and share
  read, write and delete does not block renaming that directory, but it does
  block renaming any of its ancestors (os error 5). While a `SourceIdentity`
  is alive, the session's held root therefore blocks renaming the folders
  above the checkout.
- **Directory durability is undocumented.** `FlushFileBuffers` documents no
  directory-handle behaviour and no guarantee for directory entries, so the
  journal's parent-directory flush stays Unix-only and is recorded as a gap.
- **`openat` has a Windows counterpart (2026-12-19).** `NtCreateFile` with
  `OBJECT_ATTRIBUTES.RootDirectory` set to a held directory handle opens one
  name relative to that handle, so renaming the parent away and putting a
  decoy at its name does not change what is opened (a unit test shows a
  path-based open reads the decoy). A handle opened with only
  `FILE_READ_ATTRIBUTES` serves as the root. `FILE_OPEN_NO_RECALL` together
  with `FILE_DIRECTORY_FILE` fails with os error 87, so directories open
  without it. Opens stay case-insensitive even without `OBJ_CASE_INSENSITIVE`:
  a manifest name differing only by letter case found the file.
- **The inherited ACL was not private on this host (2026-12-19).** A
  directory created under `%LOCALAPPDATA%`, where `dirs_next::data_local_dir()`
  puts the profile, inherited four allow entries. The current user, SYSTEM and
  Administrators had full control. A local group `<host>\CodexSandboxUsers`
  (described as "Codex sandbox internal group (managed)") had read and
  execute. That group held two enabled local accounts, neither of them the
  current user. A file created inside inherited the same entries. So on this
  host those accounts could read a profile and its journal. "Privacy rests on
  the inherited ACL" holds only when the data root's own ACL is private, and
  here it was not. Another tool added that entry, so other hosts will differ.
  The probe changed no ACL, and its directory was removed afterwards.
  Owner decision and fix: the engine now creates profile directories with
  `CreateDirectoryW` and the descriptor `D:P(A;OICI;FA;;;<user SID>)`, one
  protected entry for the current user and nothing for SYSTEM, Administrators
  or the sandbox group; the lock and preferences files inherit only it.

## Processes and Job Objects

- **Test processes already run inside a job.** `IsProcessInJob(current,
  NULL)` was true for every test process on this host, and that ambient job
  denies breakaway. A test of "the engine's job denies breakaway" therefore
  passes even with no engine job; tie the assertion to membership of the
  engine's own job. Nested jobs work on this host (the nested-job test
  passes).
- **Every std child inherits the engine's pipes.** std creates children with
  handle inheritance on, so even a grandchild with all-null stdio holds the
  engine's pipe handles open and keeps EOF from arriving.
  `CommandExt::inherit_handles` is nightly-only. A test that needs a
  descendant without the pipes clears `HANDLE_FLAG_INHERIT` with
  `SetHandleInformation` (one allowed unsafe call in the test helper).
- **Create-in-job is nightly-only.** `PROC_THREAD_ATTRIBUTE_JOB_LIST` needs
  std's `spawn_with_attributes`, which rustc 1.99.1 rejects (E0658). The
  engine creates the child suspended, assigns it, then resumes it, and
  records the crash window.
- **"Job empty" comes before "process exited".** The job's accounting count
  reached 0 about 0.5 to 0.8 ms before a terminated member's process object
  was signalled (measured five times out of five). The engine now holds a
  handle to each member and waits for both.
- **The lib test binary is a dangerous child.** Running it without arguments
  runs the whole suite again. Use `--list --exact __vfa_never_matches__` for a
  harmless child.
- **`.cmd` shims cannot be launched without a shell.** Bare `npm` does not
  resolve to `npm.cmd`, and `.cmd`/`.bat` files are rejected by design. Task
  4.4 added an engine resolver for `node.exe` plus `npm-cli.js`. Correction
  (2026-12-18): the earlier sentence that TUI script actions and engine gates
  do not use it yet is stale. Since commit 10738c87 `spawn_resolved` (engine
  gate executor) and the four TUI node/npm sites in `tools/vfa-tui/src/app.rs`
  launch through it.

## Helpers: Node, npm and Python (task 4.4)

- **npm lives beside node, not on PATH as an executable.** `where npm`
  returns the extensionless `npm` (a shell script) and `npm.cmd`. Neither can
  be launched without a shell. `npm.cmd` itself runs
  `"%dp0%\node.exe" "%dp0%\node_modules\npm\bin\npm-cli.js"`, so the
  resolver looks for `<node dir>\node_modules\npm\bin\npm-cli.js`. This was
  read from the installed file; no npm page documents the layout.
- **The node on PATH is a symlink.** Here `C:\nvm4w\nodejs` is a symbolic
  link into the nvm version directory, so the canonical node path is not the
  one on PATH. Resolution uses the canonical path.
- **Node needs `SystemRoot` to run any JavaScript.** `node --version` runs
  with an empty environment. Anything that executes JavaScript aborts with
  exit 134 (`Assertion failed: ncrypto::CSPRNG`) when `SystemRoot` is missing.
  No Node page says so. `npm run` also needs `PATH`, or it fails with
  `spawn cmd.exe ENOENT`. Without `TEMP`/`TMP`, `os.tmpdir()` falls back to
  the Windows temp directory. Without `LOCALAPPDATA`, npm moves its cache
  into the user profile.
- **Windows environment names that are not identifiers cannot be passed.**
  `ProgramSpec` admits only ASCII identifier names, so `ProgramFiles(x86)`
  and similar can never reach a helper. Nothing observed so far needs them.
- **npm cannot open its CLI by a verbatim path.** `canonicalize` returns
  `\\?\C:\...`. Node starts fine from a verbatim executable path, and
  `npm run` works from a verbatim working directory. Given `npm-cli.js` as
  `\\?\C:\...`, npm fails with `EISDIR: illegal operation on a directory,
  lstat 'C:'`. The resolver therefore strips the prefix, and only when the
  plain path canonicalizes back to the same file.
- **cmd.exe cuts a script argument at a line break.** `npm run <script> --
  args` goes through `cmd.exe` on Windows. An argument holding LF or CRLF
  reached the script cut at the line break. Every later argument was dropped,
  and the exit code was still 0. No injected command ran. The resolver now
  refuses CR and LF in script arguments.
- **Every other byte reached the script exactly.** This includes spaces,
  quotes, `&`, `%PATH%`, `!PATH!`, `^`, a trailing backslash, a double space,
  Ctrl-Z, an empty argument and CJK or accented text. npm's own banner line
  prints them unescaped, which looks alarming, but the script's argv is exact.
- **The Store stub has more than one spelling.** The resolver refuses
  `python3.exe` under the components `Microsoft\WindowsApps`. The 8.3 short
  names (`MICROS~1\WINDOW~1`), a trailing dot (`Microsoft.`) or a junction to
  that directory get past the name check. The stub is still never run:
  `canonicalize` fails on the App Execution Alias with OS error 1920, so
  launch admission refuses it. Only the diagnosis is weaker (not found, not
  "stub").
- **No real Python exists on this host.** Only the stub is present, so the
  real-python test prints an explicit SKIP here. In WSL it ran against
  `/usr/bin/python3`.

## Paths in the exporter (tasks 5.1 and 5.2, 2026-12-19)

- **`C:foo` depends on where you stand.** From a working directory on C:,
  Node resolves `C:foo` under that directory. From a UNC or `\\?\` working
  directory, with no `=C:` variable in the environment, `path.resolve`
  returns `C:foo` unchanged, and the exporter writes under `C:\` instead.
  Only the generic outside-directory warning says so.
- **`fs.realpathSync` and `fs.realpathSync.native` differ on Windows.** The
  JavaScript version fails with EISDIR on `\\?\C:\...` and `\\.\C:\...`;
  the native one returns the plain `C:\...` path. The exporter uses the
  JavaScript one, so it refuses those forms with a message about UTF-8 that
  is not the cause.
- **`\\localhost\C# Windows field notes: what held on a real host (2026-12-18)

Hands-on lessons from running `vfa-engine`, `vfa-tui` and `vfa-desktop`
natively on the Windows 11 reference host (build 10.0.26300, x64, NTFS,
rustc 1.99.1, MSVC target). Each entry says what we expected (often from
documentation), what the host actually did, and how the code now handles it.
Documentation describes the API; only a run shows the behaviour. Where an
entry rests on a single host it says so: it is an observation, not a
guarantee for every Windows machine.

Evidence for each entry lives in `evals/windows-native-continuation.md` unless
another file is named. Paths are relative to the repository root.

## The host and its tools

- **Python is not really there.** `python3` and `python` on Windows are the
  Microsoft Store App Execution Alias stubs, which fail instead of running.
  Every Python gate (`check_bootstrap.py`, `check_feature_boundary.py`,
  `verify.py`, `tests/validate-asset-integrity.py`) was run through WSL
  (Ubuntu 24.04). WSL in turn has no Node, so `npm run validate` cannot run in
  full in either environment. Plan for that split, and say which gate ran
  where.
- **Two Rust toolchains.** The project pins 1.99.1; the `rustc` on `PATH` was
  1.100.1. Use `cargo +1.99.1` and put `%USERPROFILE%\.cargo\bin` first on
  `PATH` in each PowerShell session.
- **Shell traps.** Git Bash rewrites `/mnt/c/...` arguments, so call `wsl`
  from PowerShell. In PowerShell, a bash `$?` inside double quotes is expanded
  by PowerShell first: use single quotes or `$LASTEXITCODE`. A here-string
  piped to `git commit -F -` was taken as a pathspec; write the message to a
  file and use `git commit -F <file>`.
- **No `sleep`.** Tests that need a long-running child use `ping -n 30
  127.0.0.1` on Windows and `sleep 30` elsewhere.

## CI does not see Windows behaviour

- `cross-platform-ci.yml` builds the Windows test binaries with `--no-run`.
  Every Windows regression in this file was invisible to CI and found only by
  running locally. A green CI run says nothing about Windows behaviour.
- **Run the neighbours, not just the target.** Two misses this week came from
  running only the tests next to the change: task 2.3 broke two
  `output_budget` tests that were not run, and a one-line `Cargo.lock` change
  broke the Desktop static contract (`provenance/toolkit.json`
  `lockfile_sha256`), which only a Python script checks. After any change to
  `tools/vfa-engine`, run the whole workspace suite and the Desktop static
  contracts (`check_bootstrap.py --documents-only --self-test`,
  `check_feature_boundary.py --self-test`, `node --test
  tests/gpui-ci-contracts.test.mjs`).
- **A Desktop lock change needs a provenance re-pin.** Any dependency change
  in the engine graph changes `tools/vfa-desktop/Cargo.lock`, which must be
  re-pinned in `tools/vfa-desktop/provenance/toolkit.json` (precedents:
  c15c5515, c3400978). Cargo features do not change a lock; new crates do.

- **A CRLF checkout changes the evidence hashes (2026-12-19).** The repository
  has no `.gitattributes`, and this host's Git defaults to
  `core.autocrlf=input`, so checkouts here are LF. A scratch clone with
  `core.autocrlf=true` checked out the Desktop `Cargo.lock`, `src/lib.rs`,
  `src/engine_bridge.rs` and `provenance/toolkit.json` with CRLF. All four
  hashed differently from their LF blobs, and `native_smoke` embeds exactly
  those bytes. Cargo accepted the CRLF lock under `--locked` and did not
  rewrite it, so nothing fails; only the recorded hashes drift.

## Files and directories

- **A directory opens only with backup semantics.** `CreateFileW` refuses a
  directory without `FILE_FLAG_BACKUP_SEMANTICS`, so the catalog loader failed
  with "Access is denied" before its own "not a regular file" check could run.
  The loader now sets the flag on Windows.
- **An open handle blocks renaming its ancestors.** notify's Windows backend
  keeps one directory handle per watched root, and Windows refuses to rename
  a directory while a handle is open anywhere below it. The catalog watch
  therefore locked the workspace that held it. The watcher now gives a nested root no watch of its own when
  a containing recursive watch covers it under the same spelling. Production
  callers still pass no workspace roots, so the checkout root stays pinned
  while the watcher runs.
- **Sharing delete matters for the handle's own object.** A handle the engine
  holds on a root (session identity) must share read, write and delete, or
  the user cannot rename or delete that root while the engine runs.
- **Paths are not spellings.** `canonicalize` returns `\\?\` verbatim paths,
  NTFS is case-insensitive, and Windows can report an 8.3 short name. Code
  that compares path text (the watcher's `classify_path`) must compare the
  spelling it will actually receive, not an equivalent one.
- **`/tmp` is not a temp directory.** It resolves to `<drive>:\tmp`, which
  usually does not exist. Use `std::env::temp_dir()`.
- **A Windows path is not a TOML basic string.** `C:\Users\...` contains `\U`,
  a TOML escape. Encode paths through the `toml` crate.
- **The argument validator rejected every backslash**, so no native path
  could be an export target. Paths now go through `validate_path_argument`,
  which admits `\` on Windows only. `(`, `)`, `&` and `?` stay rejected, so
  `C:\Program Files (x86)\...` and `\\?\` paths are refused.
- **Byte-range locks deny reads through a second handle.** The profile lock
  test could read the lock bytes only after release. This is the lock working,
  not a weaker lock.
- **Symlinks need a privilege; junctions do not.** The test process on this
  host lacks `SeCreateSymbolicLinkPrivilege`, so file-link test cases are
  skipped and say so. Directory cases use junctions (`cmd /C mklink /J`),
  which need no privilege. Tests must probe for the privilege and report a
  skip, never a pass.
- **POSIX modes do not exist.** Node on win32 reports only the read-only bit,
  so the exporter suites compare "writable" or "read-only" on win32, and the
  never-widen rule (D6/A9) has no Windows counterpart yet.
- **File identity (task 3.1).** The 128-bit `FILE_ID_INFO` from
  `GetFileInformationByHandleEx(FileIdInfo)` is used, because Microsoft says
  the 64-bit `BY_HANDLE_FILE_INFORMATION` id is not guaranteed unique on ReFS.
  Two documentation gaps were settled by running: the `FILE_ID_INFO` page
  lists its minimum client as "None supported", yet the call works on this
  Windows 11 client; and no page states the access right it needs, while a
  test shows `FILE_READ_ATTRIBUTES` is enough on NTFS. Both are observations
  on this host, not documented guarantees.
- **On NTFS the 64-bit id cannot be told from the 128-bit one.** A mutant
  that swapped `FileIdInfo` for the `BY_HANDLE` index and 32-bit serial
  passed every test: on NTFS the 64-bit index is unique and the serial is
  constant per volume. Only a ReFS volume could catch it, and making one needs
  admin rights. The choice rests on Microsoft's ReFS statement, not on a test.
- **A `FILE_READ_ATTRIBUTES` handle does not block a rename, even without
  share-delete.** A held root opened with that right alone and share read and
  write only still let the test rename the root. With read access added, the
  same missing share flag fails six tests. So the share-delete flag on the
  held root is defence in depth today; it becomes decisive the moment the
  access is widened.
- **The old `symlink_metadata` gates catch a junction first.** With only
  junctions available (no symlink privilege), a linked journal, sidecar or
  marker is refused by the path-level `is_file`/`is_symlink` checks that
  ran before the new no-follow open. Those tests would also pass without the
  new refusal; only the directory-junction case in `fs_identity` exercises
  it directly. A file reparse point that needs no privilege would close that
  gap; none is used yet.
- **Selecting a checkout through a junction is an alias, not an attack.**
  `canonicalize` resolves the junction at selection and the identity is the
  target's, as a Unix symlink alias is. What is refused is a link put under
  the root's name after selection: the root re-opened by name is then a
  reparse point, or another object than the held handle.
- **Cloud-file placeholders are hidden from the engine, not refused.**
  Correction (2026-12-18): this bullet used to say placeholders carry
  `FILE_ATTRIBUTE_REPARSE_POINT` and that the engine refuses them. That was
  false. Microsoft Learn, "Build a Cloud Sync Engine that Supports Placeholder
  Files", section "Compatibility with applications that use reparse points",
  says the cloud files API always hides its reparse points from all
  applications except sync engines and processes whose main image resides
  under `%systemroot%`. A probe on the reference host showed OneDrive
  placeholders with no `FILE_ATTRIBUTE_REPARSE_POINT` and tag 0 through an
  engine-style open, while `fsutil` (under System32) does see the tags
  `0x9000601a` and `0x9000401a`. So the engine neither sees nor refuses a
  placeholder, and the no-follow refusal does not apply to one. Reading a
  placeholder's bytes may trigger a recall from the cloud; that was not run.
  This checkout and its parent folders carry no reparse attribute on this host.
- **A held directory handle blocks renaming its ancestors, not itself.** A
  handle opened on a directory with `FILE_READ_ATTRIBUTES` and share
  read, write and delete does not block renaming that directory, but it does
  block renaming any of its ancestors (os error 5). While a `SourceIdentity`
  is alive, the session's held root therefore blocks renaming the folders
  above the checkout.
- **Directory durability is undocumented.** `FlushFileBuffers` documents no
  directory-handle behaviour and no guarantee for directory entries, so the
  journal's parent-directory flush stays Unix-only and is recorded as a gap.
- **`openat` has a Windows counterpart (2026-12-19).** `NtCreateFile` with
  `OBJECT_ATTRIBUTES.RootDirectory` set to a held directory handle opens one
  name relative to that handle, so renaming the parent away and putting a
  decoy at its name does not change what is opened (a unit test shows a
  path-based open reads the decoy). A handle opened with only
  `FILE_READ_ATTRIBUTES` serves as the root. `FILE_OPEN_NO_RECALL` together
  with `FILE_DIRECTORY_FILE` fails with os error 87, so directories open
  without it. Opens stay case-insensitive even without `OBJ_CASE_INSENSITIVE`:
  a manifest name differing only by letter case found the file.
- **The inherited ACL was not private on this host (2026-12-19).** A
  directory created under `%LOCALAPPDATA%`, where `dirs_next::data_local_dir()`
  puts the profile, inherited four allow entries. The current user, SYSTEM and
  Administrators had full control. A local group `<host>\CodexSandboxUsers`
  (described as "Codex sandbox internal group (managed)") had read and
  execute. That group held two enabled local accounts, neither of them the
  current user. A file created inside inherited the same entries. So on this
  host those accounts could read a profile and its journal. "Privacy rests on
  the inherited ACL" holds only when the data root's own ACL is private, and
  here it was not. Another tool added that entry, so other hosts will differ.
  The probe changed no ACL, and its directory was removed afterwards.
  Owner decision and fix: the engine now creates profile directories with
  `CreateDirectoryW` and the descriptor `D:P(A;OICI;FA;;;<user SID>)`, one
  protected entry for the current user and nothing for SYSTEM, Administrators
  or the sandbox group; the lock and preferences files inherit only it.

## Processes and Job Objects

- **Test processes already run inside a job.** `IsProcessInJob(current,
  NULL)` was true for every test process on this host, and that ambient job
  denies breakaway. A test of "the engine's job denies breakaway" therefore
  passes even with no engine job; tie the assertion to membership of the
  engine's own job. Nested jobs work on this host (the nested-job test
  passes).
- **Every std child inherits the engine's pipes.** std creates children with
  handle inheritance on, so even a grandchild with all-null stdio holds the
  engine's pipe handles open and keeps EOF from arriving.
  `CommandExt::inherit_handles` is nightly-only. A test that needs a
  descendant without the pipes clears `HANDLE_FLAG_INHERIT` with
  `SetHandleInformation` (one allowed unsafe call in the test helper).
- **Create-in-job is nightly-only.** `PROC_THREAD_ATTRIBUTE_JOB_LIST` needs
  std's `spawn_with_attributes`, which rustc 1.99.1 rejects (E0658). The
  engine creates the child suspended, assigns it, then resumes it, and
  records the crash window.
- **"Job empty" comes before "process exited".** The job's accounting count
  reached 0 about 0.5 to 0.8 ms before a terminated member's process object
  was signalled (measured five times out of five). The engine now holds a
  handle to each member and waits for both.
- **The lib test binary is a dangerous child.** Running it without arguments
  runs the whole suite again. Use `--list --exact __vfa_never_matches__` for a
  harmless child.
- **`.cmd` shims cannot be launched without a shell.** Bare `npm` does not
  resolve to `npm.cmd`, and `.cmd`/`.bat` files are rejected by design. Task
  4.4 added an engine resolver for `node.exe` plus `npm-cli.js`. Correction
  (2026-12-18): the earlier sentence that TUI script actions and engine gates
  do not use it yet is stale. Since commit 10738c87 `spawn_resolved` (engine
  gate executor) and the four TUI node/npm sites in `tools/vfa-tui/src/app.rs`
  launch through it.

## Helpers: Node, npm and Python (task 4.4)

- **npm lives beside node, not on PATH as an executable.** `where npm`
  returns the extensionless `npm` (a shell script) and `npm.cmd`. Neither can
  be launched without a shell. `npm.cmd` itself runs
  `"%dp0%\node.exe" "%dp0%\node_modules\npm\bin\npm-cli.js"`, so the
  resolver looks for `<node dir>\node_modules\npm\bin\npm-cli.js`. This was
  read from the installed file; no npm page documents the layout.
- **The node on PATH is a symlink.** Here `C:\nvm4w\nodejs` is a symbolic
  link into the nvm version directory, so the canonical node path is not the
  one on PATH. Resolution uses the canonical path.
- **Node needs `SystemRoot` to run any JavaScript.** `node --version` runs
  with an empty environment. Anything that executes JavaScript aborts with
  exit 134 (`Assertion failed: ncrypto::CSPRNG`) when `SystemRoot` is missing.
  No Node page says so. `npm run` also needs `PATH`, or it fails with
  `spawn cmd.exe ENOENT`. Without `TEMP`/`TMP`, `os.tmpdir()` falls back to
  the Windows temp directory. Without `LOCALAPPDATA`, npm moves its cache
  into the user profile.
- **Windows environment names that are not identifiers cannot be passed.**
  `ProgramSpec` admits only ASCII identifier names, so `ProgramFiles(x86)`
  and similar can never reach a helper. Nothing observed so far needs them.
- **npm cannot open its CLI by a verbatim path.** `canonicalize` returns
  `\\?\C:\...`. Node starts fine from a verbatim executable path, and
  `npm run` works from a verbatim working directory. Given `npm-cli.js` as
  `\\?\C:\...`, npm fails with `EISDIR: illegal operation on a directory,
  lstat 'C:'`. The resolver therefore strips the prefix, and only when the
  plain path canonicalizes back to the same file.
- **cmd.exe cuts a script argument at a line break.** `npm run <script> --
  args` goes through `cmd.exe` on Windows. An argument holding LF or CRLF
  reached the script cut at the line break. Every later argument was dropped,
  and the exit code was still 0. No injected command ran. The resolver now
  refuses CR and LF in script arguments.
- **Every other byte reached the script exactly.** This includes spaces,
  quotes, `&`, `%PATH%`, `!PATH!`, `^`, a trailing backslash, a double space,
  Ctrl-Z, an empty argument and CJK or accented text. npm's own banner line
  prints them unescaped, which looks alarming, but the script's argv is exact.
- **The Store stub has more than one spelling.** The resolver refuses
  `python3.exe` under the components `Microsoft\WindowsApps`. The 8.3 short
  names (`MICROS~1\WINDOW~1`), a trailing dot (`Microsoft.`) or a junction to
  that directory get past the name check. The stub is still never run:
  `canonicalize` fails on the App Execution Alias with OS error 1920, so
  launch admission refuses it. Only the diagnosis is weaker (not found, not
  "stub").
- **No real Python exists on this host.** Only the stub is present, so the
  real-python test prints an explicit SKIP here. In WSL it ran against
  `/usr/bin/python3`.

 works without elevation here.** Both realpath versions
  keep the UNC spelling, so one directory has two canonical roots. The
  existing-destination check still saw the same file through both.

## Rendering

- **The hosted runner is not a GPU.** `windows-2025` runners render on WARP
  ("Microsoft Basic Render Driver", `software_render` true). The local host
  renders on the RTX 5080 with `software_render` false (evals/task-8.2.md).
  Which adapter was chosen, and why the Radeon 610M was not, is still
  undetermined.

## Lessons for the next Windows session

1. Run the code on the host before trusting a document about it, and record
   which claims came from a run and which from a page.
2. Measure timing instead of assuming it (the 0.5 ms job-accounting gap).
3. Run the full workspace suite and the Desktop static contracts after every
   engine change; CI will not catch Windows behaviour.
4. Prove each new check with a deliberate break that a test catches; four
   review rounds of task 2.3 each found a check no test exercised.
5. Probe for privileges and ambient state (symlink privilege, ambient job)
   and report a skip or a confound, never a silent pass.
