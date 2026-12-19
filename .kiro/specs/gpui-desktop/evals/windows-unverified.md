# Windows UNVERIFIED inventory (2026-12-18)

This file lists every Windows obligation of the GPUI Desktop spec that has no
native Windows evidence yet. It is a status index, not new evidence: each row
points at the file that owns the obligation, and that file stays the source of
truth. Paths are relative to `.kiro/specs/gpui-desktop/` unless they start
with `tools/`.

Hands-on behaviour of the Windows host that documentation did not predict
(toolchain split, CI blind spots, file, process and rendering behaviour) is
collected in evals/windows-field-notes.md.

## Reference host and what is verified

The Windows reference host is a local Windows 11 laptop (build 10.0.26300, x64,
NVIDIA GeForce RTX 5080 Laptop GPU and AMD Radeon 610M). The owner's reply that
chose it, and how this record reads that reply, are quoted in
evals/task-8.2.md, "Owner decision (2026-12-18): Windows 11 reference host".
On it, at commit `002b4106`:

- the locked Desktop fmt, check and both clippy gates pass with rustc 1.99.1;
- the Desktop headless tests pass: 16 tests (`bridge` 4, `engine_contracts` 7,
  `process_contracts` 4, `ui` 1). `cfg` gates compile out the
  Linux/FreeBSD-only `startup` target, four Unix- or Linux-only engine cases
  and one Unix-only process case, and compile in the Windows-only
  `windows_batch_files_are_not_admitted_as_shell_free_executables` case. The
  Windows `process_contracts` set is therefore not the same four as on Linux;
- `native_smoke --scenario bootstrap --backend windows` passes twice on the
  RTX 5080 with `gpu.software_render` false and 6 painted quads.

Under R12.5 the bootstrap is native runtime verification, bootstrap scope
only. It is not R12.1 alpha acceptance. "Partial" in a row below means part of
the obligation ran on the reference host; everything else is unverified there.

## Process and Job ownership

| Obligation | Task | Status | Source |
| --- | --- | --- | --- |
| Windows owned Job and structured launcher: Job ownership, no breakaway, failure cleanup, quoted/Unicode argv, inherited-job behavior | 2.3 | Partial: on the reference host engine-owned launches start suspended in a kill-on-close Job that refuses breakaway; cancel, bounded stop/timeout and root-first exit stop the tree and observe the job empty (evals/windows-native-continuation.md, "Windows owned Job launcher (task 2.3)"). Unverified or open: the create-then-assign crash window (create-in-job is nightly-only), and any CI run. Correction (2026-12-18): the structured launcher for the gate executor and the TUI node/npm sites is no longer open; commit 10738c87 routes them through the helper resolver (rows under "Helpers and launch"), and since the Fable review fixes that routing is Windows-only (Unix keeps bare-name launches for shim managers) | tasks.md, task 2.3; design.md D7 Windows row; `tools/vfa-engine/README.md`, "Known Windows limitations"; evals/windows-native-continuation.md, "Windows owned Job launcher (task 2.3)" |
| Portable process contracts and the controlled helper | 2.1 | Partial: under the Desktop lock the four shared ProgramSpec and finite-helper cases pass, including the batch-file rejection. Unverified: a Windows case for an unrepresentable (unpaired-surrogate) argument. Correction (2026-12-18): the engine-graph async cases in `tools/vfa-engine/tests/process_contracts.rs` (`typed_launch_*`, `controlled_stdin_gate_*`, `controlled_tree_*`) and the TUI-lock run are no longer unverified; evals/windows-native-continuation.md records them passing natively (18 `process_contracts` cases, and the TUI-lock workspace run with 1372 tests passed) | evals/task-2.1.md; evals/task-2.1-dual-lock.md; `tools/vfa-desktop/tests/process_contracts.rs` |
| Bounded output with descendant cleanup on Windows | 2.4 | Partial: the Job reaches a pipe-holding descendant on stop, timeout and root-first exit, and `descendant_cleanup_verified` is set only when the job is observed empty. Open: a Windows timeout with a complete export protocol is reported as `Timeout` with no protocol error (task 2.4 / R9.8 decision); the abandoned-pipe path is untested on Windows | evals/task-2.4.md; evals/windows-native-continuation.md, "Windows owned Job launcher (task 2.3)" |
| Lifecycle races, native feasibility barrier, `--scenario admission` on all targets | 2.6 | Not started on any target; `native_smoke` has no admission scenario, and bootstrap success alone cannot complete 2.6 | tasks.md, task 2.6 and check C5 |
| Cancellation and shutdown of real blocking workers (`--scenario worker_shutdown`) | 4.7 | Not started on any target | tasks.md, task 4.7 and check C5 |
| Cancellation within the R14.4 bound against a helper process tree | 2.6 / 7.3 (needs 2.3) | Partial: `cancel()` on a helper tree completes within one shared 5 s bound on the reference host (task 2.3 tests); not measured under load or through task 2.6/7.3 scenarios | requirements.md R14.4; tasks.md, tasks 2.6 and 7.3 |

## Filesystem identity, ACLs, durability and profile locking

| Obligation | Task | Status | Source |
| --- | --- | --- | --- |
| Native file identity for session snapshots | 3.1 | Partial: implemented on the reference host since 2026-12-18 as the volume serial plus the 128-bit `FILE_ID_INFO` identifier, with no-follow opens that refuse any reparse point; the session tests pass natively there. No CI runs them, ReFS (where the 64-bit id differs) was not available, and FAT, exFAT and network shares were not tried | `tools/vfa-engine/README.md`; evals/task-3.1.md; evals/windows-native-continuation.md |
| Integrity verification of a safe root | 3.3 | Partial since 2026-12-19: implemented on Windows with handle-relative `NtCreateFile` opens (`RootDirectory`), reparse-point and kind refusal, and the Unix bounded read and identity rechecks; its tests pass on the reference host (NTFS). Differs from Unix: a name differing only by letter case reports Pass. No CI runs it; ReFS, FAT, network shares, cloud placeholders and accounts without bypass-traverse were not tried | `tools/vfa-engine/README.md`; evals/task-3.3.md |
| Private profile paths: Windows native behavior and ACL inheritance | 4.1 | Observed, and not private on the reference host (2026-12-19). A directory created under `%LOCALAPPDATA%` (the `dirs_next::data_local_dir()` root) inherits full control for the current user, SYSTEM and Administrators, plus read and execute for a local group that another tool created. That group holds two enabled accounts other than the current user, so they could read a profile there. No engine code sets or checks a Windows ACL; no requirement or design clause defines "private" for Windows. Owner decision (2026-12-19): the profile root gets its own protected ACL that grants only the current user, with no SYSTEM or Administrators entry, and everything inside inherits it. Implemented 2026-12-19 for directories the engine creates (`CreateDirectoryW` with the descriptor `D:P(A;OICI;FA;;;<user SID>)`, so there is no moment with the inherited ACL); a test on the reference host checks the created directories carry exactly that one protected entry and that the lock and preferences files inherit only it, and failed with four inherited entries (the sandbox group's among them) when the old `fs::create_dir` was put back. Owner ruling on PR #271 (REFUSE), implemented 2026-12-19: an existing profile is refused, read-only, unless the token user owns it and every access-allowed entry names only that user; this covers the root (whose DACL must also be protected), the lock, `operations.sqlite` and its `-journal`. Six negative tests run on the reference host, each checking that the ACL and bytes are unchanged. Four were run red against the previous code: an inherited-ACL root, an unprotected user-only root, and an Everyone entry on the lock or the journal. Two more, an Everyone entry on a protected root and a conditional allow entry on the lock, were added after mutants that accept any SID or any allow type survived the first four; both mutants now fail them. Unverified: the owner check (no test can give a file another owner without restore privilege), elevated sessions (new files may be owned by Administrators, which would refuse the engine's own lock or journal), `preferences.json` (no code opens it yet), and browse-only D8 end to end (no Desktop or TUI code acquires a profile yet). Without a SYSTEM entry, services running as SYSTEM can read the profile only through backup rights | evals/task-4.1.md; evals/windows-field-notes.md |
| Owner/ACL checks for profile and journal files | 4.1 / 4.2 | Partial since 2026-12-19 (owner ruling on PR #271, commit `7fee305d`). An existing root, the lock, `operations.sqlite` and its `-journal` are refused unless the token user owns them and every access-allowed entry names only that user; the row on private profile paths above has the tests and limits. Before that ruling, no requirement, design clause or task text asked for Windows owner or ACL checks (recon of requirements.md, design.md D8 and tasks.md 4.1/4.2, 2026-12-18). Unverified: the owner check, elevated sessions and `preferences.json`, which no code opens yet. The lock, the journal and its rollback journal now refuse any reparse point and are checked by identity (row below) | `tools/vfa-engine/README.md` |
| Open-versus-named identity revalidation for the profile lock, the journal store and the rollback journal | 4.1 / 4.2 | Partial: implemented on the reference host since 2026-12-18 with the same native identity; the lock, journal and sidecar tests pass there. The recheck of the rollback journal just before playback has no test that fails when it is removed (as on Unix) | `tools/vfa-engine/src/engine/profile.rs`; `tools/vfa-engine/src/persistence/operation_schema.rs`; evals/windows-native-continuation.md |
| Journal parent-directory durability | 4.2 | Not implemented on Windows (the parent-directory fsync is Unix-only). Still a gap: the `FlushFileBuffers` documentation says nothing about directory handles or directory entries, so no durability is claimed | `tools/vfa-engine/README.md`, "Known Windows limitations" |
| Exclusive profile ownership with Windows byte-range locks | 4.1 / 4.2 | Partial: the repaired `profile_ownership` suite (6 tests) passes on the reference host since 2026-12-18; whether it covers every Windows lock contention case is not checked | evals/task-4.1.md; evals/task-4.2.md |
| Journal second-link handling on Windows | 4.2 | Observed on the reference host since 2026-12-18: the staging link stays after an interrupted creation and the next open after the journal path is removed discards it. Since the file-identity wave, a staging name that is a second link to the store is recognized by native identity and removed, as on Unix, and a linked journal or sidecar is refused as found | evals/task-4.2.md; evals/windows-native-continuation.md |
| A Windows counterpart to the POSIX file-mode rules of D6, including never-widen (A9) | 5.2 | Not specified. The exporter suites now compare modes as writable or read-only on win32 and report the never-widen half as a skipped subtest naming this gap | design.md D6; evals/task-5.2.md; evals/windows-native-continuation.md |
| Export paths: drive-relative `--repo` (`C:foo`), UNC working directory, Node's own resolution | 5.1 / 5.2 | Observed on the reference host on 2026-12-19 (Node 24.15.0, not elevated, scratch directories only, logs not kept). With the working directory on C:, `--repo C:foo` resolves to that directory's `foo`; a real export and an `--apply-plan` run from another directory write there. A `\\localhost\C$\...` `--repo` or working directory is accepted, and the plan keeps the UNC spelling; a later C: spelling of the same directory without `--force` is refused as an existing destination. Findings, fixed on 2026-12-19 (Windows-only tests in `tests/export-plan.test.mjs` failed on the old code): a drive-relative `--repo` or `--apply-plan` value whose drive has no current directory is now refused before planning, and a verbatim or device spelling is refused as unsupported. As first observed: `\\?\C:\...` and `\\.\C:\...` roots or working directories were refused with the wrong diagnosis "cannot be spelled as UTF-8 text" (`fs.realpathSync` fails with EISDIR on them; `fs.realpathSync.native` resolves them). From a UNC or `\\?\` working directory with no `=C:` variable, `path.resolve("C:foo")` stays `C:foo`, and the exporter targets the drive-root resolution (`C:\foo`) with only the outside-directory warning; a real write of such a path into scratch landed there. Its `--plan-json` plan reports confirmable but records the relative `requested`, so `--apply-plan` refuses it with "PLAN_INVALID: Invalid export plan shape". A UNC working directory with a C: root triggers the outside-directory warning even for a path inside it (not changed). A drive-relative value from a working directory on another drive letter still resolves to that drive's root, as Windows itself does (inferred, no second drive here). Not tried: a second drive, a real network share, mapped drives | evals/task-5.1.md; design.md |
| Watcher shutdown and rescan on other hosts | 3.2 | Partial: the watcher unit tests pass on the reference host since 2026-12-18, after a Windows fix: a root nested in another watched workspace root no longer holds its own directory handle, which blocked renaming the containing root. Production callers pass no workspace roots, so their layout (catalog recursive, checkout root non-recursive) still blocks renaming the checkout root while the watcher runs | evals/task-3.2-watcher.md; evals/windows-native-continuation.md |

## Helpers and launch

| Obligation | Task | Status | Source |
| --- | --- | --- | --- |
| Resolve native helpers and validated launch specifications with real Windows prerequisite fixtures | 4.4 | Partial since 2026-12-18. The engine resolver (`tools/vfa-engine/src/engine/helper_runtime.rs`) resolves node.exe, the bundled npm-cli.js and python3, and builds shell-free `ProgramSpec`s with a filtered environment. Real node and npm fixtures run natively on the reference host through the owned Job launcher. No real Python fixture ran (only the Store stub exists here). No CI runs the Windows tests. Correction (2026-12-18): the earlier sentence "No caller uses the resolver yet" is stale; `SubprocessRunner`/`ConfiguredSubprocessRunner` (via `spawn_resolved`) and the four TUI node/npm sites use it since commit 10738c87, see the next rows. Since the Fable review fixes that routing is Windows-only (Unix keeps bare-name launches for shim managers) | tasks.md, task 4.4; design.md D5 and V11; evals/task-4.4.md; evals/windows-native-continuation.md |
| Launch installed `node.exe` with an explicitly resolved `npm-cli.js` (the replacement for `.cmd` shims, which are rejected by design; that rejection already passes on the reference host) | 4.4 / 5.4 | Partial: `npm_script_spec` launches `node.exe <npm-cli.js> run <script> -- <args>` on the reference host. Script names must be plain identifiers, and arguments containing CR or LF are refused. Every other tested argument reached the script exactly. Correction (2026-12-18): the sentence "The gate executor and TUI still spawn bare `npm` (task 5.4)" is stale; `spawn_resolved` in `tools/vfa-engine/src/gates/executor.rs` and the TUI `spawn_helper` in `tools/vfa-tui/src/app.rs` launch `npm` through `helper_launch` (commit 10738c87); since the Fable review fixes this happens on Windows only | design.md D5; `tools/vfa-engine/README.md`; evals/windows-field-notes.md |
| Resolve and check `python3` on Windows as a separate prerequisite without rewriting script commands or installing an alias, and give corrective instructions when Node, the npm CLI or Python is missing | 4.4 | Partial. The resolver accepts only `python3.exe`, never `python.exe`, and refuses the `Microsoft\WindowsApps` App Execution Alias stub. Each missing helper is an error that says to install it yourself or to configure an explicit path where the caller supports one, and nothing is downloaded. Until 2026-12-19 `python3` on the reference host was only the stub, so the result was Refused. Since then (owner-installed Python 3.15.3 through the Python install manager) the positive case ran on Windows: the resolver accepted the install manager's `%LOCALAPPDATA%\Python\bin\python3.exe` launcher, `--version` printed `Python 3.15.3` with exit 0, and `sys.exit(7)` came back as status 7. With that directory off PATH the same test prints SKIP, which is not counted as positive. Partial: the shortcut directory must precede `WindowsApps` on PATH, and no other Python layout (python.org classic installer, which ships no `python3.exe`) was tried | design.md D5 |
| Engine gate execution on Windows | 5.4 | Partial since 2026-12-18. `SubprocessRunner` launches gate commands named exactly `node` or `npm` through the helper resolver and the owned Job launcher. On the reference host the real gate `npm run validate:model-policy` passed through it; the old bare spawn failed with "program not found". Any other gate command, including `npm.cmd`, still launches by bare name. Correction (2026-12-18): `SubprocessRunner` has no production caller in this repository, so "gate executor wired" means the library API. The production gate path is the TUI's validation-gate launch, which goes through the same `spawn_resolved`. The trust and durable-authorization half of 5.4 is not started | `tools/vfa-engine/src/gates/executor.rs`; `tools/vfa-engine/src/gates/dag.rs`; design.md D5 |
| TUI script actions on Windows | TUI follow-up | Partial since 2026-12-18. All four TUI node/npm launches (export, model-policy apply, asset-integrity refresh and validation gate) go through the engine's `spawn_resolved`. All four sites are tested (the model-policy apply and integrity-refresh tests were added after review). The TUI itself has not been driven interactively on Windows | `tools/vfa-engine/README.md`; `tools/vfa-tui/src/app.rs` |
| Windows drive separators, spaces and Unicode keep their identities (R12.3) | 2.1 / 2.3 / 4.4 | Partial: the finite ProgramSpec launch keeps Unicode, space and drive-path identities and literal argv on the reference host, and the Job launcher keeps quoted and Unicode argv literal (task 2.3 tests). The TUI export target now admits native drive-letter paths (a backslash is no longer rejected on Windows); `(`, `)`, `&` and `?` stay rejected, so `C:\Program Files (x86)\...` and `\\?\` paths are refused. Real node and npm fixtures ran natively on the reference host (task 4.4); no real Python fixture ran on Windows (correction 2026-12-18: the earlier "real Node/npm/Python fixtures unverified" covered node and npm wrongly). A real Python fixture ran on 2026-12-19 (row above). Drive-relative and UNC export roots were observed (row on export paths). Unverified: drive-relative and UNC forms in the ProgramSpec launch itself | requirements.md R12.3; tasks.md, task 2.1; `tools/vfa-engine/tests/support/process_cases.rs` |

## Native UI, interaction and accessibility

| Obligation | Task | Status | Source |
| --- | --- | --- | --- |
| Native application/Root launch | 1.4 / 7.1 | Partial: bootstrap window handle and painted scene verified; packaged launch (V10) not | design.md facility matrix; evals/task-8.2.md |
| UI callback mutant on Windows | 1.4 | Verified on the reference host on 2026-12-19 at `ce5e3b6a` (1.99.1). The unchanged `ui` test passes. In a scratch copy at a path with a space and `é`, the Linux mutant (an empty `on_click` callback that keeps the `bootstrap-probe` id and label) fails at `tests\ui.rs:32:9` with `left: 0, right: 1`, and the restored copy passes again; an independent rerun reproduced all three with the same mutant hash. Headless test-platform evidence, not native input or pixels | evals/installation-prerequisites.md |
| Startup diagnostic when prerequisites are missing (R12.4) | 1.4 | No Windows case; `tests/startup.rs` is Linux/FreeBSD-only | `tools/vfa-desktop/tests/startup.rs` |
| Foreground bridge round trip (`--scenario bridge`) | 1.5 | Verified on the reference host since 2026-12-18 (pass^2) after the harness port; see evals/windows-native-continuation.md. Task 1.5 stays open for its other obligations | `tools/vfa-desktop/README.md`; evals/task-1.5.md; evals/windows-native-continuation.md |
| Shared engine contracts under the TUI lock graph | 1.6 | Verified on the reference host on 2026-12-19 at `ce5e3b6a` (1.99.1). Under the TUI lock (`456610ec…`), `core_contracts --locked` passes 9 of 9 by default and 9 of 9 with `--no-default-features`. Seven are the shared cases, by name the same seven that pass under the Desktop lock (`engine_contracts`, 7 of 7, rerun the same day); the other two are TUI-only. The same four Unix- or Linux-only shared cases are left out in both graphs. In a scratch copy a missing `expected.json` fails 3 cases, a wrong expected value fails 2, and a loader mutant that drops `CatalogNotFound` fails the missing-catalog case in both modes. No CI runs these on Windows | evals/task-1.6.md |
| Controls, dialogs, focus and appearance in real windows | 6.x / 6.9 | UNVERIFIED | design.md facility matrix |
| Complete native workflow scenarios on all four backend configurations | 7.1 | Not started | tasks.md, task 7.1 |
| Screen reader, IME, clipboard and application shutdown | 7.2 | UNVERIFIED; design V8 names NVDA as an example of the platform screen reader, so the Windows choice is open | design.md facility matrix and V8; tasks.md, task 7.2 |
| 200% scaling and light/dark theme | 6.9 / 7.1 | UNVERIFIED; the probe records no DPI or theme data | requirements.md R13.6, R13.8 |
| Offscreen pixels | 7.1 / 7.4 | Unavailable upstream on Windows; a skip is not PASS, native visual evidence is required | design.md facility matrix; `tools/vfa-desktop/provenance/toolkit.json` |

## Performance, visual quality and packaging

| Obligation | Task | Status | Source |
| --- | --- | --- | --- |
| Fixed performance corpus and measurement on Windows | 7.3 | Not started; Linux results are not extrapolated (R14.6) | requirements.md R14.6; tasks.md, task 7.3 |
| Native visual audit and refinement | 7.4 / 7.5 | Not started; no screenshot or pixel evidence | tasks.md, tasks 7.4 and 7.5 |
| Per-target packaging: application directory/ZIP, clean machine, unrelated CWD, unsigned status disclosed | 8.1 | Not started | design.md; tasks.md, task 8.1 |

## CI, supply chain and open questions

| Obligation | Task | Status | Source |
| --- | --- | --- | --- |
| Windows headless tests in CI | 8.2 | Not run: CI builds the Windows test binaries with `--no-run` for the Desktop and for the engine and TUI; the hosted bootstrap probe renders on WARP | `.github/workflows/cross-platform-ci.yml`; `tools/vfa-desktop/README.md`; `tools/vfa-engine/README.md` |
| Native jobs for other targets and supply-chain acceptance | 8.2 | UNVERIFIED | evals/task-8.2.md |
| Integrated-GPU (Radeon 610M) render path | 8.2 | Not determined why the RTX 5080 was chosen; the 610M path is UNVERIFIED | evals/task-8.2.md |
| Lockfile hash under a CRLF (`core.autocrlf=true`) checkout | 8.2 | Observed 2026-12-19 in a scratch clone with `core.autocrlf=true` set for that clone only: with no `.gitattributes`, Git checked `tools/vfa-desktop/Cargo.lock` out with CRLF (`w/crlf`), and its SHA-256 became `9679edf8…` instead of the LF `f8becddc…`. `native_smoke` embeds the checked-out bytes with `include_bytes!`, so its `lockfile_sha256` would differ, and so would `bootstrap_source_sha256`, `bridge_source_sha256` and `toolkit_provenance_sha256` (all four files hashed differently there). `cargo metadata --locked --offline` accepted the CRLF lock and left it unchanged. No grader compares these values automatically; a reviewer comparing them with the LF values would see a mismatch. Fixed 2026-12-19: `.gitattributes` pins those four files and `tools/vfa-tui/Cargo.lock` to `text eol=lf` (scoped to these paths, so no other file's line endings change). A scratch clone with `core.autocrlf=true` then checked the Desktop lock out as LF with the LF hash `f8becddc…`, while an unpinned file (`tools/vfa-desktop/README.md`) still came out CRLF; renormalizing the index changed nothing | evals/task-8.2.md; `tools/vfa-desktop/tests/native_smoke.rs` |
| Windows 10 floor | R12.1 | Not exercised; the reference host is Windows 11 | requirements.md, "Required native targets" |
| Legacy MSRV on Windows | 1.5 / 4.1 | Not run; only the pinned 1.99.1 was used. Rechecked 2026-12-19: the reference host has only `stable` and `1.99.1` toolchains, and the engine and TUI declare `rust-version = "1.97"`, so this needs a 1.97 toolchain install, which is not authorized | evals/task-1.5.md; evals/task-4.1.md |
| Repository gates (`npm run validate`) on native Windows | 8.2 | Partial since 2026-12-19: 46 of 46 gates pass on the reference host (Node 24.15.0, Python 3.15.3 in a project venv, `npm ci`, Developer Mode on, `core.symlinks=true`, not elevated). Fixed on the way: two hash-gate sort orders, CRLF from 28 Python writers of committed files, backslash paths in the agentic-board fixture check and the HR-RULE link check, and the NoSQL evals running WSL's `System32\bash.exe`. The last one, `validate:nosql-pattern-evals`, failed on the skills' own scripts under Git Bash (`file://` URLs from `pwd`, MSYS rewriting `/tenantId`); those scripts now convert paths only under MSYS or Cygwin, and the gate passes 16 of 16 files. Run the gates from Git Bash: from PowerShell or cmd, `bash` is the WSL launcher, which the NoSQL gate refuses. Skipped: 1 kyverno layer (no pinned kyverno CLI) and 25 export-contract tests that name a POSIX or Windows behaviour; 15 symlink tests that were skipped on win32 now run there and skip only when no link can be created; the capsule suite runs all 6. No CI runs these gates on Windows | evals/windows-field-notes.md |

## Recheck after the development-laptop setup (2026-12-19)

After Developer Mode, `core.symlinks=true`, a project Python venv and `npm ci`,
every row above was read against the new evidence. Only the repository-gates
row and the Python row changed. No other row cites a missing symlink privilege,
a missing Python or missing Node packages, so the setup could not move it:

- GUI rows (controls, dialogs, focus, screen reader, IME, clipboard, 200%
  scaling, theme) need the Desktop UI from tasks 6.x and 7.x, which does not
  exist yet, and native acceptance under R12.1, R12.5 and R16.6.
- Windows headless tests in CI, native jobs for other targets and
  supply-chain acceptance belong to task 8.2, which the owner keeps unchecked;
  running tests on Windows runners changes paid-runner triggers.
- The Radeon 610M path needs a change to the Windows graphics settings.
- Legacy MSRV needs a Rust 1.97 toolchain install; the Kyverno layer needs the
  kyverno CLI. Neither install is authorized.
- The rollback-journal recheck before playback still has no test that fails
  when it is removed, on any OS.
- Linux evidence for the Node suites comes from the `CI` job on
  `ubuntu-latest` (`npm run validate`), green at `1fbf7653`; WSL has no Node,
  and installing it there is not authorized.

## Records not changed by this update

- `design.md` and `requirements.md` keep their UNVERIFIED cells. Editing either
  file breaks the recorded approval hashes that `verify.py --design --tasks`
  checks; current status lives in this file and the task evals.
- `tools/vfa-desktop/provenance/toolkit.json` keeps two stale records:
  `facilities.native_bootstrap.windows_x64_msvc` ("UNVERIFIED", superseded by
  evals/task-8.2.md) and the hand-written `verification` block, which no
  grader reads. The file is compiled into `native_smoke` with `include_bytes!`
  and its hash is recorded as `toolkit_provenance_sha256`, so an edit changes
  the evidence hash and needs a fresh bootstrap run bound to the new value.
