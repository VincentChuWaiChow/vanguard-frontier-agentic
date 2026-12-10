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
Take a listed path that holds a device, such as a symlink to `/dev/null`.
`42c3bcd3` read it whole, hashed what it read and reported `Fail`, exit 1.
`49bb9d2c` refused it as not a regular file and reported `Missing`, exit 0. That
was an undisclosed R11.3 exit-code change, and in the fail-open direction. It
is fixed, not put to the owner. The commit message of `49bb9d2c` says any other
file type is `Missing` and names no integrity exit change.

Integrity now opens a listed path through the reader's non-blocking open
(`open_catalog_file`) and checks the type on the opened handle. A regular file
is hashed as before. A FIFO or device is `Fail` with no hash and is never read.
A path that cannot be opened or read (absent, unreadable, a socket) or a
directory stays `Missing`, as when the whole file was read. This reverses the
continuation's choice for a FIFO, which was `Missing`. No exit code had to be
kept there, since `42c3bcd3` hung on a FIFO. And rust-tui-v2 requirement 4.6
reserves `missing` for a file that does not exist on disk.

| Criterion | Result | Evidence |
| --- | --- | --- |
| RED on the previous code | FAIL as expected | The changed shared case `integrity_classifies_special_files_without_blocking` expects `Fail` for a FIFO and for a symlink to `/dev/null`, and `Missing` for a new socket row. On the code of `dee91414` it saw `Missing` for the FIFO and the device |
| TUI, both feature modes | PASS | With `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH` dropped, `cargo test --locked`: 1453 passed in 20 binaries, 0 failed, 1 ignored doctest. `core_contracts`: 12 passed, and 12 again with `--no-default-features`. `fmt --check` and `clippy -D warnings` in both modes exit 0 |
| Desktop lock graph | PASS | Toolchain 1.99.1, lock `ec550290`: `test --locked`: 20 passed (`engine_contracts` 10), 0 failed, 0 ignored. `check --locked --all-targets` and `clippy --locked --all-targets -- -D warnings` exit 0 |
| CLI parity with `42c3bcd3` | PASS, with one value change | Table below. Exit codes match `42c3bcd3` for every shape it finished without running out of memory. A device row's `actual_hash` is now null, where `42c3bcd3` gave the hash of what it read |

CLI probe of the headless integrity report with `README.md` replaced. Each cell
gives the exit code and the `README.md` row; capabilities are dropped as in the
other probes:

| `README.md` holds | `42c3bcd3` | `49bb9d2c` | This follow-up |
| --- | --- | --- | --- |
| A symlink to `/dev/null`, or a character device node `1,3` | 1, `fail`, hash of empty input | 0, `missing` | 1, `fail`, no hash |
| A block device node of an unattached loop device | 1, `fail`, hash of empty input | 0, `missing` | 1, `fail`, no hash |
| A FIFO | killed at 15 s | 0, `missing` | 1, `fail`, no hash |
| A symlink to `/dev/zero`, under a 3 GiB address-space limit | 0, `missing`, once memory ran out | 0, `missing` | 1, `fail`, no hash |
| A directory, an unreadable file, a socket, or nothing | 0, `missing` | 0, `missing` | 0, `missing` |
| A tampered regular file | 1, `fail`, with its hash | 1, `fail`, with its hash | 1, `fail`, with its hash |

A listed device is still opened, as by `42c3bcd3` and by every catalog read, but
it is no longer read. This is shared-engine evidence on Linux x86_64 only; the
full task stays unchecked.
