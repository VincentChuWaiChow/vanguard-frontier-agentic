# Task 4.4: native helper resolution and launch specifications

Scope: task 4.4 in tasks.md, design.md D5 and V11, and requirements R7.3,
R12.3, R15.3 and R15.5. This file records the first implementation, made on
the Windows 11 reference host on 2026-12-18. Task 4.4 stays unchecked.

## Built

`tools/vfa-engine/src/engine/helper_runtime.rs` provides:

- **Inputs.** `HelperSearch` takes the PATH value to scan, and `HelperSettings`
  takes explicit operator paths. Only `HelperSearch::from_process_path` reads
  ambient state. An explicit setting always wins, and a failing setting is
  never replaced by the PATH scan.
- **`resolve_node`.** Scans for `node.exe` (Unix: `node`) through `ProgramSpec`
  admission: absolute, canonical, a regular file, and `.exe` only on Windows.
  A `.cmd` setting is refused and never run. Relative PATH entries are
  skipped.
- **`resolve_npm_cli`.** Looks beside the canonical node, in the Windows layout
  `node_modules\npm\bin\npm-cli.js` first, then the Unix prefix layout
  `lib/node_modules/npm/bin/npm-cli.js`. Correction (2026-12-18): a third
  candidate exists, an `npm` entry on an absolute PATH entry whose canonical
  target is `npm-cli.js`; relative PATH entries are skipped.
- **`resolve_python3`.** Accepts only `python3.exe` (Unix: `python3`).
  `python.exe` is never accepted; it is only named in the error. Candidates
  under `Microsoft\WindowsApps` are refused before any canonicalization.
  Resolution never runs a helper.
- **`HelperError`.** Names the helper and the reason, and gives the correction:
  install it yourself or set the explicit path. It says nothing is downloaded
  or installed. Display carries no paths or environment values; the searched
  candidates are kept separately.
- **`helper_environment`.** An allowlist that also drops secret-named
  variables. The Windows list is backed by host evidence; the Unix list is not
  host-verified.
- **`node_spec` and `npm_script_spec`.** `npm_script_spec` builds
  `node <npm-cli.js> run <script> [-- args]`. Script names must be plain
  identifiers. Script arguments holding CR or LF are refused.

Correction (2026-12-18): the sentence "No caller uses the resolver yet" no
longer holds. Commit 10738c87 added, in the same module, `helper_launch`
(maps a command named exactly `node` or `npm` to a resolved `ProgramSpec`),
`npm_cli_spec` (`node <npm-cli.js> <args>`, CR and LF refused) and
`admissible_environment` (keeps every variable `ProgramSpec` admits, with no
allowlist). `spawn_resolved` in `tools/vfa-engine/src/gates/executor.rs` and
the four TUI node/npm sites in `tools/vfa-tui/src/app.rs` call them.
`SubprocessRunner` has no production caller; the TUI validation-gate launch is
the production gate path.

## Evidence

Results, the mutant table and the residuals are in
evals/windows-native-continuation.md, "Windows helper resolution (task 4.4)".
Host behaviour that documentation did not predict is in
evals/windows-field-notes.md, "Helpers: Node, npm and Python".

## Open

- A real Python fixture ran on Windows on 2026-12-19, after the owner
  installed Python 3.15.3 with the Python install manager. The resolver
  accepted its global shortcut `%LOCALAPPDATA%\Python\bin\python3.exe` (a
  launcher whose `python3.exe.__target__` names the runtime), not the
  WindowsApps stub. `real_python3_runs_when_installed` printed
  `RAN ... Python 3.15.3`, `--version` exited 0, and `-c "import sys;
  sys.exit(7)"` came back as status 7. With that directory off PATH the
  same test still prints its SKIP line, so a SKIP is never counted as a
  positive run. The shortcut directory had to come before
  `%USERPROFILE%\AppData\Local\Microsoft\WindowsApps` in the user PATH;
  `py install` reported it as missing from PATH although it was there, after
  the stub.
- The node tests have not run off Windows (WSL has no Node). Linux and macOS
  CI will run them.
- No CI runs the Windows tests.
- Correction (2026-12-18): "Not wired into callers (task 5.4)" is stale; see
  the note under "Built". The trust and durable-authorization half of 5.4 is
  not started.
