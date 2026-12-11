# Task 2.1: shared portable ProgramSpec contracts

## Scope and authority

The user requested continuing the task plan and Git commit/push. This narrow
test-only continuation extends the already admitted portable process/helper
preparation; it does not complete full task 2.1 or waive dependencies 1.4/1.5/1.6.
The source-only admission review explicitly accepted this scope without a new
production API, dependency or native ownership change.

Owned implementation paths:

- `tools/vfa-tui/tests/process_contracts.rs`
- `tools/vfa-tui/tests/support/process_cases.rs`
- `tools/vfa-desktop/tests/process_contracts.rs`

Parent also owns this evaluation, task notes and
`.workflow/ultracode/gpui-process-dual-lock/` evidence. No production code,
controlled-helper bytes, manifest/lock, frozen design/requirements, credentials,
installation or remote-CI dispatch changes are admitted. The user authorized
scoped commits and ordinary feature-branch pushes, not merges or releases.

## Contract before implementation

The workflow plan/eval contract preceded implementation. Required observations:

- Extract the existing synchronous validation, diagnostic omission, Unix native
  representation and Windows batch-rejection oracles without weakening them.
- Reuse one support source and explicit engine/helper/artifact/compiler inputs;
  included source must not mistake Desktop's manifest directory for TUI's root.
- Add one finite `ProgramSpec::command` snapshot/exit/streams contract. Observe
  literal Unicode/metacharacter argv, selected cwd/environment, nonzero exit and
  actual direct-child wait, with bounded capture and a deadline.
- Keep the existing asynchronous TUI executor/gate/tree cases and their names.
  Desktop must not acquire a direct Tokio dependency or test-support backdoor.
- Run the shared cases under TUI default/no-default and the actual Desktop lock;
  missing fixture/wrong argv/oversized capture must fail rather than skip.
- Preserve production/helper/frozen input hashes, full task checkboxes, existing
  regressions and scoped static/lint gates; source-review before publication.

## Implementation and limits

The shared test-only fixture retains its temporary directory and receives the
consumer-selected source/artifact roots and compiler explicitly. Only controlled
`snapshot`, `exit` and `streams` modes enter the new synchronous driver. They
produce small finite output; the driver waits for the direct child before bounded
reads. A deadline error requests kill and still attempts wait before assertions.
Capture permits at most 4096 bytes per stream, reading one extra byte to detect
oversize. This is **not** a production streaming/drain implementation, descendant
ownership, general environment DLP or process admission boundary.

The Unix representation case preserves native path/argv bytes in ProgramSpec and
rejects lossy JSON conversion; it does not execute the non-Unicode fake fixture.
Windows-specific guards remain present but Windows execution is unverified.
Existing asynchronous executor/tree tests remain TUI-only. Shared ProgramSpec
success must not be reported as SubprocessExecutor parity or full native proof.
The synchronous driver deadline/kill-fault path is source-reviewed, not exercised
by these finite positive/oversize oracles; no bounded-cleanup guarantee follows.

## Initial execution and final gates

Before extraction, the existing TUI process target passes eight cases. The new
Desktop wrapper is RED with exit 101 because the shared support file is absent.
After extraction, Desktop passes four cases and both TUI modes pass nine, with
zero ignored tests. An initial missing import in the new support file was fixed
before GREEN; no production defect or repair is implied.

The workflow final report records settled final runs, negative oracle results,
strict lint/format, unchanged production/helper/lock hashes, independent source
review and publication. Raw logs remain ignored; structured results and labeled
assertions retain the actual command/exit evidence. Full tasks remain unchecked.

## Verification discoveries and approved repair

The shared module is owned/formatted by the TUI's Rust 2021 crate. Desktop's Rust
2024 formatter otherwise rewrites that same foreign source differently. Its
module-level `rustfmt::skip` prevents only this duplicate traversal; TUI formats
and checks the complete support file, and both consumer formatter gates pass.
No test, compiler or clippy check is skipped.

The first full default run retained exit 101 because two existing Node fixture
tests could not find the already installed Node runtime on PATH. Complete reruns
use that existing runtime via child-only PATH; no install, property-case reduction
or global environment change is made. Those Node tests use copied synthetic
packages and temporary targets, not a live user repository or operational apply.

Repository validation also flagged the previous Compose test's quoted blank
assignment as a credential-shaped multiline pattern. The user explicitly
approved one test-only repair: compare name, separator and empty value tuples.
The real password file and secret scanner remain unchanged. Blank-template and
nonblank-template negative checks pass; the focused repair is committed separately
as `3229ba59`. This does not change Compose runtime configuration.

The verification-only timebox was replanned to 40 minutes before the initial cap,
with no added implementation or agents. Initial environment/validator failures
remain recorded, not relabeled as successful skips.

## Final settled results

| Check | Result | Evidence |
| --- | --- | --- |
| Shared cases | PASS | Desktop 4; TUI 9 per mode, including all original cases; zero ignored in these targets |
| Full regressions | PASS | Default 1205, no-default 983, Desktop 14 passed; each TUI mode has one pre-existing ignored doctest |
| Negative oracles | PASS negative | Relocated positive exits 0; wrong argv, missing helper and oversized finite capture each exit 101 |
| Lint/format/graphs | PASS | Strict all-target lint including explicit native target; canonical shared formatter; both normal graphs and boundary mutants |
| Repository gates | PASS | Final npm run validate exits 0; initial failure and approved repair retained |
| Scope/review | PASS scoped | Original oracle tokens/protected bytes unchanged, source reviewer requests no repair; no full native/task inference |

Exact commands, initial misses, source/log hashes and review disposition are in
`results/command-results.json`, `verification-transcript.md`,
`final-source-settlement.json`, `isolated-oracles.json` and
`approved-compose-repair.json` under the workflow root. Raw ignored logs remain
local-only. Post-commit Git readback is recorded by the parent handoff rather
than inferred from these verification results.
