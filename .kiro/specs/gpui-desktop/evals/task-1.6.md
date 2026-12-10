# Task 1.6 evaluation: installation-free shared cases

## Authorization and boundaries

Defined before implementation for the user-authorized installation-free wave.
This is preparation only: the full task checkbox and dependencies remain unchanged.
No installs, dependency/toolchain changes, remote CI, pushes, global configuration
or unrelated edits. Parent owns module/manifest wiring, evals, serialized Cargo
and separate no-reply local commits. Preserve other workers' files.

## Observable checks

- Extract all five existing core behavioral cases without changing test names,
  independent expected payloads, negative mutants, schemas or fixture inventory.
- Both consumer wrappers call the same shared functions with explicit fixture
  roots derived from their manifest directories, not fixed host paths/CWD/home.
- Execute the real TUI core_contracts target with default and no-default features
  using locked offline dependencies. Missing or wrong fixtures must fail, not skip.
- Format both wrappers and shared source. Inspect Desktop wrapper wiring and
  actual consumer metadata closure, but label Desktop execution UNVERIFIED.
- Preserve frozen fixtures, approved requirements/design, dependencies and pins.
  Existing full-suite baseline failures cannot be relabeled as a green gate.

## Deferred full obligations

Desktop behavior under its own lock and native compilation require task 1.4;
shared source or TUI-only results do not prove both-consumer parity. Full task 1.6
stays unchecked. Status: checks defined; implementation not yet graded.

## Results: preparatory slice only

| Criterion | Result | Evidence |
| --- | --- | --- |
| Shared cases and fixtures | PASS | Parent diff against pre-extraction source: same five test names, assertions and independent expected values; all eight compatibility fixture hashes unchanged |
| TUI behavior | PASS | Locked offline core_contracts: five passed default and five passed no-default, no ignored/skipped tests |
| Formatting | PASS | Actual cargo +stable fmt --check for TUI and Desktop (including shared source traversal), both exit 0 |
| Engine boundary | PASS | Actual normal engine subtree checked under TUI and Desktop locks; 31 boundary mutants reject |
| Desktop execution/parity | UNVERIFIED | No native prerequisites installed; second consumer test execution deferred, full task 1.6 unchecked |
| Full-suite baseline | UNVERIFIED this slice | No production behavior changed; previous 17/11 failures not relabeled as success |

Commands (all local; CARGO_HOME and shared target selected from existing caches):

```bash
cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --test core_contracts
cargo +stable test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --test core_contracts
cargo +stable fmt --manifest-path tools/vfa-tui/Cargo.toml --check
cargo +stable fmt --manifest-path tools/vfa-desktop/Cargo.toml --check
python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path tools/vfa-tui/Cargo.toml --self-test
python3 tools/vfa-tui/tests/check_feature_boundary.py --manifest-path tools/vfa-tui/Cargo.toml --consumer-manifest tools/vfa-desktop/Cargo.toml
```

Route: one bounded built-in worker (serving model/effort unobservable), parent
source comparison and independent graders. No assertion changes or repair needed.
No dependencies, frozen approvals, user stores, global files or Git remotes changed.

## Continuation (2026-12-10): special-file cases under both locks

Scope: owner-requested FIFO and error-classification fixes in
`federation/integrity.rs`, `federation/registry.rs` and `policy/parser.rs`, which
open files through the existing bounded regular-file reader in `catalog::loader`
(R11.6 applies because both consumers load these engine modules). Four cases
were added to the shared `tests/support/engine_cases.rs`, so both wrappers now
run ten shared functions. Every call that could block runs on a worker thread
with a 10-second bound, and a failed `mkfifo` fails the test instead of skipping it.

Integrity opens a listed file through the reader's non-blocking open and
regular-file check (`open_regular_file`), then hashes it in chunks with no size
cap, as `42c3bcd3` hashed every listed file. An independent refuter showed that
an earlier draft, which read listed files through the 20 MiB cap, reported a
tampered file padded past the cap as missing and exited 0, where `42c3bcd3`
exited 1. `--validate-config` now skips a registry or policies path only when
the loader reports it absent, so a path that exists but cannot be opened is a
configuration error there too, as it is in the headless report.

| Criterion | Result | Evidence |
| --- | --- | --- |
| RED on the base | FAIL as expected | At `42c3bcd3` the three special-file cases time out on a FIFO |
| RED on the first draft | FAIL as expected | 8 passed, 3 failed: FIFO and directory rows were `Fail`, and a path under a regular file (ENOTDIR) was a parse error instead of absent |
| RED, oversize listed file | FAIL as expected | On the capped draft, `integrity_hashes_listed_files_beyond_the_catalog_size_cap` saw both rows `Missing` with no hash, where `Fail` and `Pass` were expected |
| RED, `--validate-config` | FAIL as expected | Before the `main.rs` change, `cli_validate_config_reports_unopenable_registry_and_policies` saw a registry symlink loop skipped as not found, exit 0. The `42c3bcd3` binary does the same: with a symlink loop as the registry or as the policies file, `--validate-config` prints `not found (skipping validation)` and exits 0 |
| TUI, both feature modes | PASS | `core_contracts`: 12 passed default and 12 passed `--no-default-features`; `integration_tests cli_validate_config`: 1 passed |
| Desktop lock graph | PASS | `cargo +1.99.1 test --locked --test engine_contracts` at Desktop lock `ec550290`: 10 passed |
| Report service | PASS | `report_service_contracts`: 20 passed, with no expectation changed |
| Formatting under both editions | PASS | `rustfmt --edition 2021 --check` and `rustfmt +1.99.1 --edition 2024 --check` on the shared file; both consumer `cargo fmt --check` runs exit 0 |
| CLI parity with `42c3bcd3` | PASS, with changes that need owner approval (R11.3) | Same exit codes and rows for absent, ENOTDIR, dangling, directory and invalid UTF-8 inputs, and a listed file of any size is hashed as before; FIFOs no longer hang. Changed for `--registry` and `--policies`, in the headless report and in `--validate-config`, reproduced on both binaries: a FIFO, `/dev/null` or another character device, or a pipe such as `<(cat file)` is refused as `not a regular file`, exit 2 (`42c3bcd3` hung on a FIFO and read the others, exit 0); a file over 20 MiB is refused as too large, exit 2 (read, exit 0); a path that exists but cannot be opened or checked (ELOOP, EACCES on a parent, ENAMETOOLONG) is an error, exit 2, where `42c3bcd3` treated it as absent: policies 0 to 2 in the headless report, both paths 0 to 2 in `--validate-config`, and the registry's headless exit stays 2 with `load error` instead of `not found`. Wording: errors gain a `could not open:` prefix, a directory reads `not a regular file` instead of `Is a directory (os error 21)`, and a registry reload of a deleted file reports `file not found`. A listed device was not checked here; see the follow-up below |
| Integrity time bound | Disclosed | A listed path that streams without end (a symlink to `/proc/self/pagemap`) or a very large file is hashed to EOF with bounded memory (about 23 MB peak, per the refuter) but unbounded time, and is never reported `Missing` or `Pass`. `42c3bcd3` read the whole file into memory: on a 1 TiB sparse tampered file it reported `Missing` and exited 0 in 1.2 s (reproduced), a fail-open this change removes at the cost of runtime |

Independent refuters reviewed both fixes. The integrity fix was accepted with no
regression against `42c3bcd3` across 16 row shapes; a later refuter found a
regression outside them, a listed device (see the follow-up below). The `--validate-config` fix
was accepted with fixes: the exit-code changes above were found or confirmed there,
and four doc comments were corrected. The `--validate-config` test drives ELOOP for
both paths; EACCES on a parent needs dropped capabilities and was checked only at
the CLI.

Pre-existing and not changed here (follow-ups):

- `--validate-config` ignores rule-level policy errors (`parse_errors`), so a
  policies file with an invalid rule is reported valid, exit 0, while the headless
  report exits 2. `develop` has the same code.
- The headless summary reports `[PASS] all clear` and a 100% score next to exit
  code 2 when the policies file cannot be loaded (`42c3bcd3` does this for a
  directory). This change routes more inputs to that path.
- A file named with a trailing separator is treated as absent (ENOTDIR) by both
  binaries; the loader docs now say so.

This is shared-engine evidence on Linux x86_64 only. It does not complete task 1.6,
native compilation on other targets, or any native acceptance; the full task stays
unchecked.

## Follow-up (2026-12-10): a listed FIFO or device fails integrity

A later independent refuter found a regression outside the 16 row shapes above.
Take a listed path that holds a device, such as a symlink to `/dev/null`, where
the listed file is not empty. `42c3bcd3` read it to its end, hashed what it read
and reported `Fail`, exit 1. `49bb9d2c` refused it as not a regular file and
reported `Missing`, exit 0. That was an undisclosed R11.3 exit-code change, and
in the fail-open direction. `22dac7d9` fixes the fail-open change. The commit
message of `49bb9d2c` says any other file type is `Missing` and names no
integrity exit change.

Integrity now opens a listed path through the reader's open
(`open_catalog_file`), which is non-blocking on Unix, and checks the type on the
opened handle. A regular file is hashed as before. On Unix, a FIFO or device
that opens is `Fail` with no hash and is never read. A path that cannot be
opened or read (absent, unreadable, a socket, a regular file whose read fails,
`/dev/tty` with no controlling terminal) or a directory stays `Missing`, as when
the whole file was read. This reverses the continuation's choice for a FIFO,
which was `Missing`. A FIFO or device is never the regular file the manifest
lists, and `Fail` keeps the exit 1 that `42c3bcd3` gave a device it read to its
end when the listed file is not empty.

The fix is not exact parity. Against `42c3bcd3`, these shapes change from exit 0
to exit 1, in the fail-closed direction, and need owner approval under R11.3:

- A device or FIFO in place of a listed file whose recorded content is empty: a
  symlink to `/dev/null`, a character node `1,3`, a block node of an unattached
  loop device, or a FIFO whose writer closes without writing. `42c3bcd3` read
  empty input and reported `pass`. No entry of this repository's
  `catalog/asset-integrity.json` records empty content (0 of 10,844), so these
  need another workspace's manifest or a future empty listed file.
- A FIFO whose writer streams exactly the listed bytes. `42c3bcd3` reported
  `pass`; it hung only on a FIFO with no writer.
- A device that opens but fails on read: `/dev/loop-control` (EINVAL),
  `/dev/fuse` (EPERM) or `/dev/net/tun` (EBADFD). `42c3bcd3` reported `missing`.
- A device that streams without end: `/dev/zero`, `/dev/urandom` or `/dev/full`
  under a 3 GiB address-space limit. `42c3bcd3` reported `missing` once memory
  ran out.

No probed shape goes the other way, from exit 1 on `42c3bcd3` to exit 0. A
device row's `actual_hash` is now null, where `42c3bcd3` gave the hash of what
it read. Report quality, which the CLI JSON does not show, is `Current` for a
FIFO or device row, as for any `Fail` row. It was `Partial` on `49bb9d2c`, and
on `42c3bcd3` for a device that fails on read.

Two related points are recorded, not changed. The engine's separate findings
classifier (`engine::findings::integrity_findings`, so far called only by
`tests/relationship_integrity.rs`) reports a FIFO, device or symlink as
`Unavailable`; task 3.3 keeps it separate by design, and how the Desktop shows
these rows is a task 3.3 (R5.3) question. Task 3.3's Positive in `tasks.md` says
the legacy verifier's path and error handling is unchanged; task 1.6's
continuation changed it (`49bb9d2c`, `22dac7d9`), so that approved sentence no
longer holds as a statement of fact. It is left as approved, for the owner to
reword with the R11.3 decision.

| Criterion | Result | Evidence |
| --- | --- | --- |
| RED on the previous code | FAIL as expected | The changed shared case `integrity_classifies_special_files_without_blocking` expects `Fail` for a FIFO and for a symlink to `/dev/null`, and `Missing` for a new socket row. On the code of `dee91414` it saw `Missing` for the FIFO and the device. That log came from a draft of the test before `cargo fmt`, with the same expectations; a refuter re-ran the committed test on that code: 11 passed, 1 failed, with `c-fifo` and `g-device` `Missing` |
| TUI, both feature modes | PASS | With `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH` dropped, `cargo test --locked`: 1453 passed in 20 binaries, 0 failed, 1 ignored doctest. `core_contracts`: 12 passed, and 12 again with `--no-default-features`. `fmt --check` and `clippy -D warnings` in both modes exit 0 |
| Desktop lock graph | PASS | Toolchain 1.99.1, lock `ec550290`: `test --locked`: 20 passed (`engine_contracts` 10), 0 failed, 0 ignored. `check --locked --all-targets` and `clippy --locked --all-targets -- -D warnings` exit 0 |
| CLI parity with `42c3bcd3` | Changed, fail-closed; needs owner approval (R11.3) | The list above and the table below. No probed shape goes from exit 1 to exit 0. A device row's `actual_hash` is now null |

CLI probe of the headless integrity report with `README.md` replaced. Each cell
gives the exit code and the `README.md` row; capabilities are dropped as in the
other probes, and each run is killed at 15 s:

| `README.md` holds | `42c3bcd3` | `49bb9d2c` | `22dac7d9` and later |
| --- | --- | --- | --- |
| A symlink to `/dev/null`, or a character device node `1,3` | 1, `fail`, hash of empty input | 0, `missing` | 1, `fail`, no hash |
| A block device node of an unattached loop device | 1, `fail`, hash of empty input | 0, `missing` | 1, `fail`, no hash |
| Either of the above, or a FIFO whose writer closes without writing, with the listed content empty | 0, `pass`, hash of empty input | 0, `missing` | 1, `fail`, no hash |
| A FIFO with no writer | killed at 15 s | 0, `missing` | 1, `fail`, no hash |
| A FIFO whose writer streams the listed bytes | 0, `pass`, hash of those bytes | 0, `missing` | 1, `fail`, no hash |
| A symlink to `/dev/loop-control`, `/dev/fuse` or `/dev/net/tun` | 0, `missing` | 0, `missing` | 1, `fail`, no hash |
| A symlink to `/dev/zero`, `/dev/urandom` or `/dev/full`, under a 3 GiB address-space limit | 0, `missing`, once memory ran out | 0, `missing` | 1, `fail`, no hash |
| A symlink to `/dev/tty`, run with no controlling terminal | 0, `missing` | 0, `missing` | 0, `missing` |
| A directory, an unreadable file, a socket, or nothing | 0, `missing` | 0, `missing` | 0, `missing` |
| A tampered regular file | 1, `fail`, with its hash | 1, `fail`, with its hash | 1, `fail`, with its hash |
| An empty regular file, with the listed content empty | 0, `pass` | not run | 0, `pass` |

Rows 3, 5, 6 and 8, the `/dev/urandom` and `/dev/full` cases of row 7, and the
last row come from the next refuter round and were reproduced here. The last
column was run on a build of the current tree, whose code sections are identical
to a build of `22dac7d9`'s engine (see the pins below).

A listed device is still opened, as by `42c3bcd3` and by every catalog read, but
it is no longer read.

### Pins for the restored exit and a failed read

The next refuter round found that no test pinned two behaviours: the restored
exit 1, which survived a reporter mutant that counts only `Fail` rows with a
hash (the refuter ran 1,073 tests against it, all passing), and `Missing` for a
regular file whose read fails.
Two test additions in `e80b0a39` pin them; that commit's engine edit only
rewords comments that claimed `/dev/null` parity and Unix-only guarantees
without a qualifier.

| Criterion | Result | Evidence |
| --- | --- | --- |
| CLI pin of the exit 1 | RED and GREEN | `cli_operational_partial_and_compliance_exit_codes_are_exact` now also links `README.md` to `/dev/null` (Unix) and expects exit 1, `fail_count` 1 and a null hash. In a separate worktree it fails with exit 0 when a FIFO or device is `Missing`, as on `49bb9d2c`, and when the reporter counts only hashed `Fail` rows; it passes on the committed code |
| Read-error row | RED and GREEN | On Linux the shared case adds `i-readerr`, a symlink to `/proc/self/mem`, whose read fails with EIO at offset 0: `Missing`, no hash. It fails when a failed read is `Fail`; the CLI pin, which does not cover it, still passes there. It passes on the committed code under both consumers |
| Engine edit is comments only | PASS | Built twice in one worktree with the same command and incremental compilation off, before and after the edit: `.text`, `.rodata` and `.data.rel.ro` hashes are identical |
| Re-run for the pins | PASS | DAC capabilities dropped. TUI: `fmt --check` and `clippy -D warnings` in both feature modes exit 0; `core_contracts` 12 passed in both modes; `integration_tests headless_reports` 15 passed; `federation::integrity` unit tests 10 passed. Desktop, toolchain 1.99.1, lock `ec550290`: `fmt --check` and `clippy --locked --all-targets -- -D warnings` exit 0; `engine_contracts` 10 passed. The shared file passes `rustfmt --check` under editions 2021 and 2024. The full suites were not re-run |

A block device is covered only by the CLI probe above: creating a device node
needs privileges a test cannot assume. This is shared-engine evidence on Linux
x86_64 only; the full task stays unchecked.
