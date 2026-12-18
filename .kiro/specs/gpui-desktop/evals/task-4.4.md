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
  `lib/node_modules/npm/bin/npm-cli.js`.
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

No caller uses the resolver yet. The TUI's bare `node` and `npm` spawns and the
gate executor belong to task 5.4 and a TUI follow-up.

## Evidence

Results, the mutant table and the residuals are in
evals/windows-native-continuation.md, "Windows helper resolution (task 4.4)".
Host behaviour that documentation did not predict is in
evals/windows-field-notes.md, "Helpers: Node, npm and Python".

## Open

- No real Python fixture ran on Windows; only the Store stub exists on the
  reference host.
- The node tests have not run off Windows (WSL has no Node). Linux and macOS
  CI will run them.
- No CI runs the Windows tests.
- Not wired into callers (task 5.4).
