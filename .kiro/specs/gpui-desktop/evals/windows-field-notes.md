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
  where. Correction (2026-12-22): superseded since 2026-12-19. With Node, a
  project Python venv and Developer Mode, all 46 gates pass natively on this
  host from Git Bash, with the skips that row lists
  (evals/windows-unverified.md, "Repository gates"; the
  steps are in the `npm run validate` entries below).
- **Two Rust toolchains.** The project pins 1.99.1; the `rustc` on `PATH` was
  1.100.1. Use `cargo +1.99.1` and put `%USERPROFILE%\.cargo\bin` first on
  `PATH` in each PowerShell session. Update 2026-12-22: the Desktop pin moved
  to 1.100.1, so use the channel in `tools/vfa-desktop/rust-toolchain.toml`
  rather than a number from this file. Entries dated before that day ran on
  1.99.1.
- **Merging a lock change needs the provenance hash too.** Merging `master`
  on 2026-12-21 moved the Desktop `Cargo.lock` to rusqlite 0.44.0 but left
  `provenance/toolkit.json` with the old `lockfile_sha256`, and the merge was
  pushed that way: `check_bootstrap.py` failed with "Lock hash drift". The
  Desktop fmt, clippy and tests had all passed, because none of them reads the
  provenance file. After any change to the Desktop lock, run
  `check_bootstrap.py --self-test` as well. Its live check also needs
  `cargo fetch --locked` first when the lock gains a crate for another target
  (here `sqlite-wasm-rs`), because it runs `cargo tree --offline --target all`.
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
  Correction (2026-12-22): since 2026-12-20 (`a3579495`) that workflow runs
  the engine, TUI and Desktop headless tests on `windows-latest`
  (evals/windows-unverified.md, "Windows headless tests in CI"). It opens no
  native window, so a green run is still not native Windows evidence.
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
  rewrite it, so nothing fails; only the recorded hashes drift. Correction
  (2026-12-22): fixed on 2026-12-19. `.gitattributes` now pins those four
  files and `tools/vfa-tui/Cargo.lock` to LF (evals/windows-unverified.md,
  "Lockfile hash under a CRLF"). Other files are not pinned.

- **`npm run validate` ran natively on Windows for the first time
  (2026-12-19).** With Node 24.15.0 and the install manager's Python 3.15.3,
  31 of 46 gates passed; each gate ran on its own, not chained. Of the 15
  failures:
  - 8 were missing packages only: pip ones from `tests/requirements-ci.txt`
    (cfn-lint, PyYAML, jsonschema) were not installed, and
    `validate:release-notes` needs `semantic-release` from `npm ci`.
  - 2 were a real defect, now fixed: `validate-asset-integrity.py` and
    `validate-skill-manifest.py` sorted `Path` objects, and a
    `WindowsPath` sorts case-insensitively, so the same bytes were hashed in
    another order and both manifests read as stale. A `--write` on Windows
    would have rewritten them in that order and broken Linux CI. They now
    sort by case-sensitive path component, which is the order Linux always
    used, so the committed manifests did not change.
  - The eval-tooling grader ran `git show HEAD:<path>` with backslashes,
    which Git does not find; it now passes a `/` path. Its other two errors
    are symlink tests.
  - The rest create real symlinks without checking for the privilege, which
    this host lacks (`os.symlink` WinError 1314, Node EPERM): two tests in
    `tests/mods.test.mjs`, F28b and F28c in
    `tests/test-vfa-export-coverage.test.mjs` (F28c passes with a
    junction), and tests in the eval-tooling, harness-rules and istio
    suites. `validate:harness-rules` also fails because this clone has
    `core.symlinks=false`, so the two rule links are checked out as text
    files. These need symlink privilege (Developer Mode) or a skip when it is
    missing; none was changed.

- **With the packages installed, 39 of 46 gates passed (2026-12-19).** The
  owner authorized project-local installs: a virtual environment beside the
  clone (`vanguard-frontier-agentic.venv`, Python 3.15.3; inside the clone,
  `markdownlint-cli2 "**/*.md"` and codespell would walk it) with
  `tests/requirements-ci.txt`, and `npm ci` from the committed lockfile. A
  Windows venv has no `python3.exe`, and every gate calls `python3`; a copy of
  the venv's `python.exe` named `python3.exe` resolves first on `PATH` and
  reports the venv as `sys.prefix`. Node 24.15.0 satisfies 480 of 482 engine
  ranges in the lockfile; `semantic-release` and `@semantic-release/core` ask
  for `>=26.13` (release CI uses Node 26), yet `validate:release-notes` passed.
  Of the 8 gates that had failed only for packages, 6 now pass:
  - `validate:agentic-board` failed for a defect the missing PyYAML had hidden.
    `_build_fixtures.py --check` compared `str(relative_to(...))`, which has
    backslashes on Windows, with `/` keys, and reported all 199 fixtures stale.
    Its writer also used `write_text` without `newline`, which writes CRLF on
    Windows. It now compares `as_posix()` keys and writes LF; an extra or
    edited fixture is still reported stale, and a rewrite changes no file.
  - `validate:nosql-pattern-evals` passed 7 of 16 files. Its failures run Bash
    snippets against fake CLIs: symlinks (WinError 1314), a fake CLI written
    with CRLF (`/usr/bin/env: 'python3\r'`), a Windows path with its
    backslashes eaten by Bash, `syntax error: unexpected end of file`, and
    temporary directories still locked at cleanup (WinError 32 and 5).
  The other 5 failures (`install-coverage`, `eval-tooling`, `harness-rules`,
  `istio-review-suite`, `mods`) are the symlink tests above.

- **Python `write_text` writes CRLF on Windows, and the integrity manifest
  hashes bytes.** `npm run manifest:write` on this host wrote
  `catalog/skill-manifest.json` with CRLF; `validate:asset-integrity` then
  failed, and a manifest refreshed over those bytes would fail on Linux, where
  Git checks the file out with LF. Both manifest writers now pass
  `newline="\n"`. So do the 25 other writers of committed files in `scripts/`
  and `tests/` (board, agent and routing-fixture generators,
  `harness-profiles-doc.py`, the tool-tier and harness-rules `--write` paths).
  Before, each wrote every file with CRLF on this host; after, the same runs
  write bytes identical to HEAD, and their Linux output is unchanged. The
  remaining calls without `newline` write temporary files inside tests.

- **Developer Mode is a registry value, and the toggle can fail to set it.**
  The owner switched it on once and `AllowDevelopmentWithoutDevLicense` under
  `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock` stayed
  unset; symlinks still failed from PowerShell, Python, Node and `mklink`. The
  second attempt set it to 1, and all four then created file and directory
  links in a session that is not elevated, without a new logon. Check the
  value, not the switch.

- **A clone made without the privilege keeps `core.symlinks=false`.** Git
  writes it into `.git/config` at clone time, which overrides the
  `core.symlinks=true` in Git for Windows' system config. Setting it to true
  for the repository and checking out only the two rule links (both
  unmodified) turned them into real links. Git writes their target with
  backslashes (`..\..\.agents\rules\harness-authoring.md`).

- **With real symlinks, the original tests pass.** At `73b09ab1`, in a clean
  worktree, 44 of 46 gates passed: `install-coverage`, `eval-tooling`,
  `istio-review-suite` and `mods` needed only the privilege. Two did not:
  - `validate:harness-rules` compared the link text with
    `os.path.relpath`, which has backslashes on Windows, so links written
    with `/` failed and messages differed. The gate now compares with `/` on
    Windows only, where both characters separate, and still resolves the link
    to the rule file. Removing that conversion fails `test_the_real_links_hold`
    on Windows, because Git wrote that link with backslashes. The suite also
    wrote its rule variants with CRLF, ran `npm` by bare name (Windows needs
    `npm.cmd`), and expected an absolute link to read back without the
    `\\?\` prefix Windows adds.
  - `validate:nosql-pattern-evals`. The main cause was not on the earlier
    list: `subprocess.run(["bash", ...])` starts `System32\bash.exe`, the WSL
    launcher, because CreateProcess searches System32 before `PATH`. That
    explains the eaten backslashes and the locked temporary directories. The
    evals now run `shutil.which("bash")`, write fake CLIs and send stdin as LF,
    and join `PATH` with `os.pathsep`. From a shell whose `PATH` has System32
    first (PowerShell, cmd), `which` still finds the WSL launcher, so the gate
    now refuses that bash by name instead of failing tests. 13 of 16 files
    pass; the 3 left fail on the skills' own scripts under Git Bash: `file://`
    URLs built from `pwd` become `file:///c/...` (OCI `create-table.sh`, the
    DynamoDB embedding commands), and MSYS rewrites
    `--partition-key-path /tenantId` to `C:/Program Files/Git/tenantId`
    (Azure `provision.sh`). The real CLIs would see the same arguments.
    Fixed in the skills: under `MINGW*`, `MSYS*` or `CYGWIN*` (`uname -s`), the
    asset and work directories go through `cygpath -m` (`C:/...`), and the
    one `az` call carries `MSYS2_ARG_CONV_EXCL=/tenantId` ("Filesystem Paths",
    MSYS2 docs). Elsewhere neither runs, and Linux argv is byte-identical. A
    bash launcher that runs native Python, shaped like the Azure CLI's, now
    receives `/tenantId` and opens every `file://C:/...` path. The gate then
    passes 16 of 16 files on Windows.

- **Skips on win32 that only meant "no symlinks" were audited (2026-12-19).**
  17 tests in the export-contract and capsule suites skipped on every Windows
  host because they create links. With the links real, each was run with the
  skip removed and the guard it covers disabled in a scratch copy:
  - 15 now run on Windows and skip only when the capability probe cannot
    create a link. Each fails when its guard is disabled.
  - Three of those needed test changes only. Windows has no `O_NOFOLLOW`
    (Node, "File open constants"), so a source or destination swapped for a
    link is opened through it, and the exporter's fstat identity check refuses
    it as "changed while reading"; the test asserts that exact line there. A
    path through a file is ENOENT on Windows (libuv maps no error to ENOTDIR),
    so the exporter names that link as dangling. An installed path is printed
    with `\`.
  - 3 stay skipped on Windows with a cited reason. Windows applies `..` in a
    relative link target to the text ("Creating Symbolic Links", Microsoft
    Learn: "Any dots (..) in this new path replace components that appear
    before the dots"), so the two layouts where a link climbs out of another
    link cannot be built; and file names cannot hold C0 control characters
    ("Naming Files, Paths, and Namespaces").
  - Export contracts on Windows: 107 tests, 82 pass, 25 skipped (was 38).
    The capsule suite runs all 6.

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
  skip, never a pass. Correction (2026-12-22): since Developer Mode was set
  on 2026-12-19, this host creates file and directory links without elevation
  (see "Developer Mode is a registry value" above). This entry records no
  rerun of the skipped file-link cases.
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
- **No real Python existed on this host until 2026-12-19.** Only the stub
  was present, so the real-python test printed an explicit SKIP. In WSL it
  ran against `/usr/bin/python3`.
- **The Python install manager's `python3.exe` is a launcher.** In
  `%LOCALAPPDATA%\Python\bin` each alias (`python3.exe`, `python3.15.exe`,
  `python3-64.exe`) is the same 644,608-byte launcher with a `.__target__`
  file naming the runtime under `pythoncore-3.15-64`. It passes the exit
  status through (7 came back as 7). The resolver accepts it; it refuses the
  WindowsApps stub.
- **PATH order decides which `python3` wins.** The shortcut directory sat
  after `WindowsApps` in the user PATH, so `python3` still named the stub,
  and `py install` said the directory was not on PATH at all. Moving it
  ahead of `WindowsApps` fixed both. Running programs, including the
  editor's terminals, keep their old PATH until restarted.

## Paths in the exporter (tasks 5.1 and 5.2, 2026-12-19)

- **`C:foo` depends on where you stand.** From a working directory on C:,
  Node resolves `C:foo` under that directory. From a UNC or `\\?\` working
  directory, with no `=C:` variable in the environment, `path.resolve`
  returns `C:foo` unchanged, and the exporter wrote under `C:\` instead,
  with only the generic outside-directory warning. The exporter now refuses
  such a value before planning.
- **`fs.realpathSync` and `fs.realpathSync.native` differ on Windows.** The
  JavaScript version fails with EISDIR on `\\?\C:\...` and `\\.\C:\...`;
  the native one returns the plain `C:\...` path. The exporter uses the
  JavaScript one, so it refused those forms with a message about UTF-8 that
  was not the cause. It now refuses them as unsupported spellings.
- **`\\localhost\C$` works without elevation here.** Both realpath versions
  keep the UNC spelling, so one directory has two canonical roots. The
  existing-destination check still saw the same file through both.

## Authorized installs (2026-12-20)

- **Rust 1.97 for the declared MSRV.** `rustup toolchain install 1.97
  --profile minimal` put rustc 1.97.1 in the user profile beside `stable` and
  `1.99.1`. `cargo +1.97 test --locked` with its own `CARGO_TARGET_DIR` kept
  the stable build cache intact; it passed 1503 tests, 0 failed, 1 ignored.
- **Kyverno CLI v1.20.0.** The Windows archive's SHA-256 matched the release
  `checksums.txt`, whose Linux entry is the hash
  `.github/workflows/kyverno-policy-fixtures.yml` already pins. Unpacked under
  `%LOCALAPPDATA%\Programs\kyverno\v1.20.0`; it is not on PATH. The gate uses
  it only through `KYVERNO_CLI`, as a Windows path (`cygpath -w`). With it set
  the kyverno suite skips nothing; pointed at another binary it fails the
  pinned-version check, as it should.
- **A test-only hook in journal recovery.** The vetted sidecar can be swapped
  on Windows while the vetting handle is still open, because that handle allows
  delete sharing; the swapped copy has a new file ID, and the recheck refuses it.

## Rendering

- **The hosted runner is not a GPU.** `windows-2025` runners render on WARP
  ("Microsoft Basic Render Driver", `software_render` true). The local host
  renders on the RTX 5080 with `software_render` false (evals/task-8.2.md).
  Why not the Radeon 610M (determined 2026-12-20): GPUI walks
  `EnumAdapters` from index 0, and index 0 is the adapter showing the desktop
  primary. Here the RTX 5080 drives both outputs and the 610M none, so the
  610M comes second. `EnumAdapterByGpuPreference(MINIMUM_POWER)` would put the
  610M first, but GPUI never calls it (evals/task-8.2.md).
- **A per-app graphics preference moves GPUI to the 610M.** A temporary
  `GpuPreference=1;` value for the test binary under the user's
  `UserGpuPreferences` key made the same bootstrap paint on the Radeon 610M
  (6 quads, `software_render` false). The value was removed afterwards.
- **The OS appearance is not the drawn theme (2026-12-22).** Kit's
  `gpui_kit::init` sets the Light theme. Only the application's `run()` then
  follows the OS (`tools/vfa-desktop/src/lib.rs:143-145`). A test or probe
  that calls `init` alone draws Light on a host whose OS appearance is Dark,
  while `Window::appearance` still reports Dark. Records up to 2026-12-21
  took that "Dark" for the theme. Record the theme mode with the frame, not
  the OS appearance alone (evals/task-6.3-windows.md, "Windows follow-ups
  (2026-12-22)").
  Correction (2026-12-22, second round): the sync is now in
  `vfa_desktop::init`, which `run()` and the `appearance` and `reflow`
  scenarios call. "`init` alone" above means Kit's `gpui_kit::init`.
- **At 150% the small class icon equals the 48 px image scaled (2026-12-22).**
  The window class's small icon is 24x24, and its pixels equal the 48 px
  image of icon resource 1 scaled to 24 px with `CopyImage`, not the 24 px
  image stored in the resource (201 of 576 pixels differ). That Windows
  builds it that way is not shown; only the pixels are identical. It was read on the test binary's
  window. A hand-tuned small image in the `.ico` is therefore not what this
  window class carries here.
- **Wall-clock budgets fail under host load, and the UIA focus check is
  intermittent (2026-12-22).** While `npm run validate` ran, the
  `screenshots` scenario timed out twice at its 60 s budget. The `a11y` check
  "UIA focus is on the path field" failed in three runs reported by the
  implementing agent, once on unchanged code: GPUI reported the window active
  and the path field focused while UI Automation reported no focused
  element. Other builds were running on the host that hour, but three more
  `a11y` runs passed in the same period, so load is not shown to be the
  cause. Both scenarios passed later with no known build running. Run native
  scenarios on an idle host, and record that host load was not measured.
  Note (2026-12-22, second round): the check can also fail in long
  blocks. An implementing agent's runs failed twice, at 11:32 and 11:34
  (the next run, 8 s later, passed), then passed 16 of 16 at 11:43 to
  11:45. At 12:51 to 12:54 the check failed 9 of 9 runs with no other
  build running, on the new code and on the previous commit's. One run at
  13:06 passed again on the same code. GPUI reported the window active and
  the path field focused each time, so its own flag does not catch the
  state. The session was not locked; which window held the OS keyboard
  focus or the foreground was not read. Cause not established.
- **A record written while the tree is being edited says "dirty"
  (2026-12-22).** The performance record stores the commit and whether the
  tree is dirty. The first release runs were made while the records were
  being written, so they say `dirty: true` and cannot be cited as clean.
  Commit or stash everything, start the run, and leave the tree alone
  until it ends.
- **Kit does not follow a live appearance change by itself (2026-12-22).**
  `Theme::sync_system_appearance` is one-shot and nothing in Kit observes
  the window appearance. An application has to subscribe with
  `Window::observe_window_appearance` for each window; `vfa_desktop::init`
  does that as each `Root` is created. GPUI calls the observers once just
  after a window opens, which is the only way the tests here can reach
  them: a live OS change was not made, because it is a system setting.
- **The small class icon differs between two binaries of one crate
  (2026-12-22).** At 150% the window of `vfa-desktop.exe` carries the
  24 px image of `brand/vfa.ico` (0 differing pixels), while the window of
  the `native_smoke` test binary carries the 48 px image scaled to 24 px.
  Both embed the same icon resource. Why they differ is not known.
- **Doubled text overflows a fixed-width sidebar (2026-12-22).** In a
  real window with the rem doubled, the product name is wider than the
  168 px sidebar and is drawn across its border into the main area. In the
  evidence image it seems to stop at "Vanguar", but that is where the
  harness's redaction of the checkout path begins. No check notices: the
  name is not a critical control, overpainting is not judged, and the
  headless test platform's text is not DirectWrite's. Look at a masked
  image twice before reading a cut as clipping.
  Fixed the same day with an ellipsis; without the fix the name's box was
  232 px wide from x = 80, so it ran 144 px past the edge, not the 20 px
  that showed before the mask.
  Later the same day the owner chose wrapping instead: the name now moves
  below the mark and onto two lines, and nothing is cut.
- **A box inside its parent does not show that its text is (2026-12-22).**
  With `.whitespace_nowrap()` in place of `.truncate()` the name's box
  still shrinks to the sidebar, and its text is painted over the main
  area again. Every box check passes. Only a look at the drawn frame
  right of the sidebar's edge fails.
- **A box 0.6 px narrower than its text shows no ellipsis (2026-12-22).**
  At the default size the shaped name is 115.9 px. In a 115.3 px box the
  image still shows it whole; in a 103.3 px box it is cut with an ellipsis
  after twelve characters.
  So a width check against the shaped text is stricter than the eye.
- **An encoded PowerShell script has a size limit you reach quietly
  (2026-12-22).** `-EncodedCommand` is UTF-16 in base64, about 2.7
  characters of command line for each character of script, and Windows
  refuses a command line over 32,767 characters. About twenty added
  lines, code and comments, took the UIA reader from 29,344 to 32,016 with
  LF and 32,756 with CRLF. Nothing failed here, because this checkout is
  LF; a reviewer found it by counting. The scenario now drops comment
  lines and CRLF before encoding.
- **GPUI's "window active" is not "OS foreground" (2026-12-22).** Read
  from the pinned sources, not observed: the active flag is seeded from
  `GetActiveWindow`, the thread's active window, while the keyboard focus
  UI Automation reports comes from AccessKit, whose flag is seeded from
  `GetForegroundWindow`. Both then follow `WM_ACTIVATE`, so they can
  disagree from their seeds until the next such message. The reader now
  records whether the window is the foreground window; no failing run has
  carried that answer yet.
  Later the same day ten failing runs carried it, all "no", with GPUI
  reporting the window active each time. See the next note.
- **A new window is not always the foreground window when it is read
  (2026-12-22).** From 15:00 to 15:26 ten `a11y` runs in a row read a
  window that was not the OS foreground window before or after the read
  (two samples per run, not a watch). Eight ran that round's changed
  code; two ran the committed tree, which had passed at 14:09. In those
  runs UI Automation reported keyboard focus on no element, and the
  application binary started by `app_launch` reported none either,
  although both ran normally. What held the foreground was not read, and
  nothing may be done about it from the harness. Whether leaving the
  desktop alone during a run is enough to get the foreground was not
  tried.
- **GPUI breaks a wrapped line before the space that does not fit
  (2026-12-22).** A text "Vanguard Frontier" wrapped in a narrow box drew
  its second line indented by one space. Two boxes, one per word, in a
  wrapping row give two left-aligned lines. A word in such a box does not
  shrink: where it is wider than the row it is cut at the clipping
  parent's edge.
- **The headless test platform's text is wider than a real font's
  (2026-12-22).** At the doubled text size each word of the sidebar name
  is 135 px wide in the headless tests and 124 and 101 px in a real
  window. So a headless test can judge where boxes are, not whether a
  text fits.
- **A theme colour set on the live theme is lost at the next change of
  mode (2026-12-22).** Kit rebuilds every colour from the theme it holds
  for the mode, also when the mode is set to the value it already has. A
  lasting change edits that held theme (`Theme::light_theme`) and gives
  it a name of its own, because Kit's theme registry puts back any theme
  it knows by name whenever the registry changes. Use hex values: Kit
  reads a named colour from a rounded lightness (45.1% for `neutral-500`,
  where `#737373` is 45.098%).
- **Kit's Light theme writes one colour under a key its schema does not
  read (2026-12-22).** `description_list_label.foreground` in the theme
  file, `description_list.label.foreground` in the schema (gpui-component
  0.9.1). The value is dropped without a message and the colour follows
  muted text. Comparing all theme colours by name before and after a
  change shows such things; reading the theme file does not.
- **A focus ring is a border only on a control that has one
  (2026-12-22).** Kit sets a focused control's border to the ring colour
  and adds a 3 px band at half opacity around it. A primary or ghost
  button has no border, so the band is all there is, and at half opacity
  it is below 3:1 in both modes. Read from the pinned source and
  computed, not looked at in a frame.
- **`test_support()` needs an element with an id and a hitbox
  (2026-12-22).** It works on a `div().id(..)`, not on `img`, so a mark
  that tests must find sits in a `div` of its own.
- **A real window can be measured without activating it, with care
  (2026-12-22).** The `reflow` and performance children open their windows
  without activation and never call `Window::resize`, which is reported to
  activate a window on Windows. GPUI may hold an inactive window's frames
  to one per 33.3 ms, which can only lengthen a sample; whether it applied
  is not recorded. The timing is not an upper bound on what a user sees:
  the OS input path and the compositor are not in it.

## Incident: OS-level keystrokes reached another application (2026-12-20)

What happened. An exploratory, uncommitted PowerShell script inspected the
Desktop through Windows UI Automation (UIA) and also sent OS-level
keystrokes with `System.Windows.Forms.SendKeys`. No owner authorization
covered global input injection. The script launched the Desktop it had
built and gave UIA focus to the path field. It typed a temporary checkout
path and Enter, and the checkout loaded. After the load, UIA reported focus
on an unnamed pane, not on the Desktop window. The script never checked
which window had the foreground before each keystroke.

Effects:

- Confirmed: 16 Tab and 3 Shift+Tab keystrokes went to another application
  that had the foreground, a web browser. The script's own output shows
  focus moving through that page's controls.
- Uncertain: the script then failed on a missing element. In Windows
  PowerShell that error does not stop the script. The keystrokes `alpha`,
  Down, Enter, Down, Down and Enter may therefore also have reached the
  browser, and an Enter on a focused link would open it. The output
  neither confirms nor rules this out. Nothing else in the browser was
  read or recorded.
- The Desktop process the script started was stopped, and no copy was left
  running.

Why the Desktop lost focus is investigated under task 6.3
(evals/task-6.3-windows.md). The owner ruling of the same day forbids global
OS-level keyboard and mouse injection on this host, with or without
foreground checks. Read-only UIA inspection is allowed only of the launched
process and its window. The rule is recorded once, in CLAUDE.md
("Operating stance").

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
6. Never send OS-level input to drive a UI under test: it goes to whatever
   window has the foreground (incident above).
