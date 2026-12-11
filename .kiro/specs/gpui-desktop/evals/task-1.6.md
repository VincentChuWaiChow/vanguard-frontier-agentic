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
| CLI parity with `42c3bcd3` | PASS, with changes the owner approved on 2026-12-11 (R11.3) | Same exit codes and rows for absent, ENOTDIR, dangling, directory and invalid UTF-8 inputs, and a listed file of any size is hashed as before; FIFOs no longer hang. Changed for `--registry` and `--policies`, in the headless report and in `--validate-config`, reproduced on both binaries: a FIFO, `/dev/null` or another character device, or a pipe such as `<(cat file)` is refused as `not a regular file`, exit 2 (`42c3bcd3` hung on a FIFO and read the others, exit 0); a file over 20 MiB is refused as too large, exit 2 (read, exit 0); a path that exists but cannot be opened or checked (ELOOP, EACCES on a parent, ENAMETOOLONG) is an error, exit 2, where `42c3bcd3` treated it as absent: policies 0 to 2 in the headless report, both paths 0 to 2 in `--validate-config`, and the registry's headless exit stays 2 with `load error` instead of `not found`. Wording: errors gain a `could not open:` prefix, a directory reads `not a regular file` instead of `Is a directory (os error 21)`, and a registry reload of a deleted file reports `file not found`. A listed device was not checked here; see the follow-up below |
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
that opens is `Fail` with no hash. The code does not read it; the tests pin
only that it is not read to its end (see round 7). A path that cannot be
opened or read (absent, unreadable, a socket, a regular file whose read fails,
`/dev/tty` with no controlling terminal) or a directory stays `Missing`, as when
the whole file was read. The one exception, since the lease fix below, is an
open that still fails with `WouldBlock` when its retries end: it is `Fail`
with no hash. On Linux that is a file that a lease still holds off, or another
`EAGAIN` such as a fanotify listener's denial. On macOS it is also the slave
of a locked pty, whose open returns `EAGAIN` (`ptsopen` in XNU's
`bsd/kern/tty_dev.c`); that is a reading of the source, not a run.
This reverses the continuation's choice for a FIFO, which was `Missing`. A FIFO
or device is never the regular file the manifest lists, and `Fail` keeps the
exit 1 that `42c3bcd3` gave one whose bytes, read to their end, differ from the
listed ones.

The fix is not exact parity. Against `42c3bcd3`, and `develop` alike (round 7),
these shapes change from exit 0 to exit 1, in the fail-closed direction, and
needed owner approval under R11.3 (approved 2026-12-11; see "Owner decision"
at the end of this file):

- A FIFO or device whose bytes, read to their end, are exactly the listed ones.
  `42c3bcd3` hashed them and reported `pass`. Probed: a symlink to `/dev/null`,
  a character node `1,3`, a block node of an unattached loop device, or a FIFO
  whose writer closes without writing, each where the listed content is empty;
  a FIFO whose writer streams the listed bytes and closes; a pty fed the listed
  bytes; and a read-only loop device over a copy of a listed file. No entry of
  this repository's `catalog/asset-integrity.json` records empty content (0 of
  10,844). A loop device's size is a whole number of 512-byte sectors, and 13
  non-empty entries have such a size.
- A device that opens but fails on read: `/dev/loop-control` (EINVAL),
  `/dev/fuse` (EPERM) or `/dev/net/tun` (EBADFD). `42c3bcd3` reported `missing`.
- A device that streams without end: `/dev/zero`, `/dev/urandom` or `/dev/full`
  under a 3 GiB address-space limit. `42c3bcd3` reported `missing` once memory
  ran out.
- A FIFO whose writer streams without end (row 16). Under a 3 GiB address-space
  limit `42c3bcd3` reported `missing` once memory ran out: within 7 s with a
  fast writer, after about 25 s with a shell loop of `cat`. Round 6 listed it as
  a hang, because its probe, with that loop and the same limit, was killed at
  15 s, before memory ran out.
- An untampered listed file whose write lease another process keeps taking
  again. `42c3bcd3`'s blocking open waited for the lease to be given up, then
  read the file and reported `pass`. See the lease fix below.
- A listed file whose every open a fanotify permission listener denies with
  `EAGAIN`, tampered or not. `42c3bcd3` reported `missing` at once; the open now
  retries for 46 s and the row is `Fail` (round 7).
- By the code, not run: on macOS, the slave of a locked pty, whose open returns
  `EAGAIN` (`ptsopen` in XNU), which `42c3bcd3` reported `missing`; and on
  Linux, with a `lease-break-time` longer than the open's 46 s of retries, a
  lease holder that ignores the break, which `42c3bcd3` waited out before
  hashing the file. Both are now `Fail` after 46 s.

Outside integrity, under a lease taken again, the registry or policies file now
makes the report and `--validate-config` exit 2 (since `49bb9d2c`), and any
catalog file the report loads makes the report exit 3 (since `1da390e7`, so
already on `42c3bcd3`), where `develop` exits 0. Probed: `catalog/asset-integrity.json`
and, in round 8, `catalog/skills.json`. The manifest also lists `catalog/skills.json`,
so the final tree waits out both of its opens and exits 3 after 93 s. A FIFO at
`catalog/skills.json`, which hung `develop`, exits 3 at once, also since
`1da390e7`. Round 7 has the table.

These shapes hung `42c3bcd3` until it was killed at 15 s, and now exit 1: a FIFO
with no writer, a FIFO whose writer holds it open without closing, a symlink to
`/dev/ptmx`, and a symlink to `/dev/tty` run with a controlling terminal.

From `22dac7d9` to `ba72fede` one shape still went the other way, from exit 1
on `42c3bcd3` to exit 0 (on `49bb9d2c` the device and FIFO shapes of rows 1, 2
and 12 did too): a
tampered listed file under such a lease reported `missing`. It was not among
the shapes probed when `ba72fede` said that no probed shape went that way. The
lease fix restores exit 1; with it, no probed shape goes from exit 1 on
`42c3bcd3` to exit 0. A device row's `actual_hash` is now null, where
`42c3bcd3` gave the hash of what it read. Report quality, which the CLI JSON
does not show, stays `Current` for a FIFO or device row, as for a `Fail` row
with a hash. It was `Partial` on `49bb9d2c`, and on `42c3bcd3` for a device that
fails on read, or a device or FIFO that runs it out of memory. Since round 8 a
test pins `Current` for a `/dev/null` row (`report_service_contracts`); without
the reporter's regular-file check it gives `Partial`.
A `Fail` row with no hash on a regular file, which only an open still failing
with `WouldBlock` gives, counts as unreadable since round 7, so integrity
quality is `Unavailable` when every listed row is unreadable, else `Partial`.
The reporter tells these rows apart by a stat of the path after the verifier
has run, so a path replaced in between is classed by its new type, as for a
`Missing` row; the row and the exit code are not affected. A device whose open
fails with `WouldBlock`, such as the macOS pty slave above, stays `Current`.
From the lease fix to round 7 it left quality `Current`, contrary to task
3.4's Negative; the shared lease case in round 7 pins `Unavailable`.

Two related points are recorded, not changed. The engine's separate findings
classifier (`engine::findings::integrity_findings`, so far called only by
`tests/relationship_integrity.rs`) reports a FIFO, device or symlink as
`Unavailable`; its non-blocking open does not retry a lease, and any open error
other than `NotFound` is `Unavailable` there too. Task 3.3 keeps it separate by
design, and how the Desktop shows these rows is a task 3.3 (R5.3) question.
Task 3.3's Positive in `tasks.md` says the legacy verifier's path and error
handling is unchanged. Task 1.6's continuation changed it (`49bb9d2c`,
`22dac7d9` and the lease fix), so that Positive is not met. It is left as
approved, with a dated note under task 3.3, for the owner to reword with the
R11.3 decision or to have the change reverted.

| Criterion | Result | Evidence |
| --- | --- | --- |
| RED on the previous code | FAIL as expected | The changed shared case `integrity_classifies_special_files_without_blocking` expects `Fail` for a FIFO and for a symlink to `/dev/null`, and `Missing` for a new socket row. On the code of `dee91414` it saw `Missing` for the FIFO and the device. That log came from a draft of the test before `cargo fmt`, with the same expectations; a refuter re-ran the committed test on that code: 11 passed, 1 failed, with `c-fifo` and `g-device` `Missing` |
| TUI, both feature modes | PASS | With `CAP_DAC_OVERRIDE` and `CAP_DAC_READ_SEARCH` dropped, `cargo test --locked`: 1453 passed in 20 binaries, 0 failed, 1 ignored doctest. `core_contracts`: 12 passed, and 12 again with `--no-default-features`. `fmt --check` and `clippy -D warnings` in both modes exit 0 |
| Desktop lock graph | PASS | Toolchain 1.99.1, lock `ec550290`: `test --locked`: 20 passed (`engine_contracts` 10), 0 failed, 0 ignored. `check --locked --all-targets` and `clippy --locked --all-targets -- -D warnings` exit 0 |
| CLI parity with `42c3bcd3` | Changed, fail-closed; owner-approved 2026-12-11 (R11.3) | The list above and the table below. With the lease fix no probed shape goes from exit 1 to exit 0; before it, a tampered file under a lease taken again did. A device row's `actual_hash` is now null |

CLI probe of the headless integrity report with `README.md` replaced. Each cell
gives the exit code and the `README.md` row; capabilities are dropped as in the
other probes, and each run is killed at 15 s (row 14's loop device at 30 s,
row 16 at 90 s):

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
| An empty regular file, with the listed content empty | 0, `pass` | 0, `pass` | 0, `pass` |
| A FIFO whose writer streams bytes that differ from the listed ones, or closes without writing, with the listed content not empty | 1, `fail`, hash of what it read | 0, `missing` | 1, `fail`, no hash |
| A FIFO whose writer holds it open, after writing the listed bytes or nothing | killed at 15 s | 0, `missing` | 1, `fail`, no hash |
| A pty fed the listed bytes in raw mode, whose read ends a second after the last byte, or a read-only loop device over a copy of a listed 2,048-byte file | 0, `pass`, hash of those bytes | 0, `missing` | 1, `fail`, no hash |
| A symlink to `/dev/ptmx`, or to `/dev/tty` run with a controlling terminal | killed at 15 s | 0, `missing` | 1, `fail`, no hash |
| A FIFO whose writer streams the listed bytes without end, under a 3 GiB address-space limit | 0, `missing`, once memory ran out | 0, `missing` | 1, `fail`, no hash |

Rows 3, 5, 6 and 8, the `/dev/urandom` and `/dev/full` cases of row 7, and row
11 were found in the next refuter round, rows 12 to 15 in the round after it
(round 6), and row 16 in round 7. Row 14's loop device stands in for the listed
2,048-byte file `agents/aws/aws-compliance-evidence-mapper-agent/harnesses/codex.toml`,
not `README.md`. In round 7 every cell was run again on fresh builds of
`42c3bcd3`, `49bb9d2c`, `ba72fede` and the final tree, and of `develop`
(`c8c6f97d`), each in its own target directory. `49bb9d2c` and `ba72fede` were
checked out in turn in one scratch worktree; the final tree was built
incrementally in the main checkout.
Each result matched the table; `ba72fede` and the final tree gave the last
column, and `develop` gave the same exit and row as `42c3bcd3` in every row.
Before round 7, row 11 had not been run on `49bb9d2c`, and rows 12 to 14 on
`42c3bcd3`, and row 13 and the pty case of row 14 on `49bb9d2c`, rested only on
refuter logs (see the round-7 corrections).

A listed device is still opened, as by `42c3bcd3` and by every catalog read.
The code no longer reads it; the tests pin only that it is not read to its end.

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
| CLI pin of the exit 1 | RED and GREEN | `cli_operational_partial_and_compliance_exit_codes_are_exact` now also links `README.md` to `/dev/null` (Unix) and expects exit 1, `fail_count` 1 and a null hash. In a separate worktree it fails with exit 0 when a device is `Missing`, as on `49bb9d2c`, and when the reporter counts only hashed `Fail` rows; it passes on the committed code. It has no FIFO row; the shared case covers a FIFO. It is a headless CLI test, so it pins the report's exit in the TUI graph only; the Desktop runs the shared case, which checks rows, not the exit |
| Read-error row | RED and GREEN | On Linux the shared case adds `i-readerr`, a symlink to `/proc/self/mem`, whose read fails with EIO at offset 0: `Missing`, no hash. It fails when a failed read is `Fail`; the CLI pin, which does not cover it, still passes there. It passes on the committed code under both consumers. It tells the two apart only where `/proc/self/mem` opens: with no `/proc`, or in a process that is not dumpable, the row is `Missing` through the open, and that mutant passes |
| Engine edit is comments only | PASS | Built twice in one worktree with the same command and incremental compilation off, before and after the edit: `.text`, `.rodata` and `.data.rel.ro` hashes are identical |
| Re-run for the pins | PASS | DAC capabilities dropped. TUI: `fmt --check` and `clippy -D warnings` in both feature modes exit 0; `core_contracts` 12 passed in both modes; `integration_tests headless_reports` 15 passed; `federation::integrity` unit tests 10 passed. Desktop, toolchain 1.99.1, lock `ec550290`: `fmt --check` and `clippy --locked --all-targets -- -D warnings` exit 0; `engine_contracts` 10 passed. The shared file passes `rustfmt --check` under editions 2021 and 2024. The full suites were not re-run |

A block device is covered only by the CLI probe above: creating a device node
needs privileges a test cannot assume. This is shared-engine evidence on Linux
x86_64 only; the full task stays unchecked.

### Lease fix and corrections (round 6)

The round-6 refuters found that integrity failed open under a file lease from
`49bb9d2c` to `ba72fede`. On Unix the shared open (`open_catalog_file`) is
non-blocking. A non-blocking open that conflicts with a lease fails at once with
`EWOULDBLOCK` and starts the lease break, where a blocking open waits for the
holder (F_GETLEASE(2const), Linux man-pages 6.19). The shared open retries on a
fixed schedule for 46 s, past the kernel's default `lease-break-time` of 45 s,
and then returns `WouldBlock`. Integrity mapped every open error to `Missing`,
so a tampered file whose lease another process keeps taking again reported
`missing`, exit 0. Per the same page, only a regular file can be leased, and
only by a process whose filesystem UID owns it or that has `CAP_LEASE`.

The probe holds a write lease on the listed `README.md` from a second process.
Whenever a break starts, that process gives the lease up and takes a fresh one,
checking every 20 ms. Each run is killed at 100 s, with capabilities dropped as
in the other probes:

| `README.md` holds | `42c3bcd3` | `49bb9d2c` and `ba72fede` | The lease fix |
| --- | --- | --- | --- |
| A tampered regular file, its lease taken again | 1, `fail`, with its hash, within 2 s | 0, `missing`, after 47 s | 1, `fail`, no hash, after 47 s |
| The untampered file, its lease taken again | 0, `pass`, within 2 s | 0, `missing`, after 47 s | 1, `fail`, no hash, after 47 s |

The fix is one function in `federation/integrity.rs`: an open error of kind
`WouldBlock`, which the shared open returns only once its retries end, is `Fail`
with no hash; every other open error stays `Missing`. The first row restores
`42c3bcd3`'s exit 1. The second is a fail-closed change that needs owner
approval under R11.3, with the list above. A holder that gives the lease up for
good was not probed, nor one that ignores the break until the kernel removes
the lease: by the code, the retries then open the file within 46 s and hash it
as before, provided `lease-break-time` is under 46 s (the default is 45 s).
With a longer `lease-break-time`, such a holder makes the open fail with
`WouldBlock`, so the row is `Fail`, where `42c3bcd3`'s blocking open waited the
break out and hashed the file. Registry and policy loads use the same open
since `49bb9d2c`. Under such a lease they make the report and
`--validate-config` exit 2 after about 46 s with `could not open: Resource
temporarily unavailable (os error 11)`, where `develop` and `42c3bcd3` exit 0;
see round 7.

| Criterion | Result | Evidence |
| --- | --- | --- |
| RED on the previous rule | FAIL as expected | New unit test `an_open_still_held_off_by_a_lease_fails_closed` in `federation::integrity`: with the new function returning `Missing` for every error, it failed with left `Missing`, right `Fail`. It passes on the committed code: `federation::integrity` 11 passed |
| A listed device is not read to its end | RED and GREEN | The shared case adds `g-endless`, a symlink to `/dev/zero`: `Fail`, no hash. A mutant that reads a FIFO or device to its end before refusing it makes the shared case fail under the TUI at its 10 s bound, with a message that says "blocked on a FIFO" for this device too; without the new row, the shared case passes on that mutant, and so does the CLI test. Both pass on the committed code. This row was named "never read" until round 7, where a mutant that reads 64 KiB first passed both tests |
| The `actual_hash` key is present | RED and GREEN | The CLI pin now asserts that the `README.md` row has the key `actual_hash` with a null value; `is_null()` also passed for a row without the key. A mutant that omits the key from a `Fail` row with no hash makes it fail at `tests/integration/headless_reports.rs:499`; the previous assertion and the shared case pass on that mutant. It passes on the committed code |
| CLI parity of the other shapes | Unchanged by the fix | Eleven shapes (the baseline, a tampered file, `/dev/null`, a character node, a block node, a FIFO, `/dev/zero`, a directory, an unreadable file, a socket, nothing) give the same exits and rows on fresh builds of `ba72fede` and of the final tree, run in round 7 with the listed `README.md` present for the baseline. The log first cited here was a copy of the `ba72fede` run, with no `README.md` in its baseline (round-7 corrections) |
| R11.6 for the lease rule | Not met in round 6; met in round 7 | In round 6 the lease rule was pinned only by a unit test, which runs in the TUI crate's own tests and not under the Desktop lock, and this row said a shared case would need a crate such as `libc` in the Desktop test crate. That overstated it: round 7 adds a shared case that calls `fcntl` through a raw `extern "C"` declaration, with no new dependency and no lock change (below) |
| Targeted gates for the fix and pins | PASS | DAC capabilities dropped. TUI: `fmt --check`; `clippy --all-targets -D warnings` in both feature modes, 0 warnings; `core_contracts` 12 passed in both modes; `integration_tests headless_reports` 15 passed; `federation::integrity` 11 passed. Desktop, toolchain 1.99.1, lock `ec550290`: `fmt --check` and `clippy --locked --all-targets -- -D warnings` exit 0; `engine_contracts` 10 passed. The shared file passes `rustfmt --check` under editions 2021 and 2024 |

Corrections to the record. These earlier claims were wrong or too broad:

- The messages of `e80b0a39` and `ba72fede`, and this file before this round,
  said `Fail` restores `42c3bcd3`'s exit 1 for a device read to its end in place
  of a non-empty listed file. That holds only where the bytes read differ from
  the listed ones: a pty or loop device that yields exactly the listed bytes
  reported `pass` on `42c3bcd3` (row 14).
- The message of `ba72fede` and this file said `42c3bcd3` hung only on a FIFO
  with no writer. It also hung on a FIFO whose writer holds it open, on
  `/dev/ptmx`, and on `/dev/tty` with a controlling terminal (rows 13 and 15).
- This file said no probed shape goes from exit 1 on `42c3bcd3` to exit 0. That
  held only for the shapes probed then: a tampered file under a lease taken again
  did, until the lease fix.
- This file said the shapes with empty listed content need another workspace's
  manifest. A loop device needs only a listed size that is a whole number of
  512-byte sectors, which 13 entries have.
- The pins table said the CLI pin fails when a FIFO is `Missing`. It has only a
  device row.
- `tasks.md` listed "a FIFO with a writer" among the shapes that go from exit 0
  to exit 1. A FIFO whose writer sends other bytes, or closes without writing,
  kept exit 1 (row 12), and one whose writer holds it open hung `42c3bcd3`
  (row 13).

This is shared-engine evidence on Linux x86_64 only; the full task stays
unchecked.

### Report quality, a shared lease case and more R11.3 shapes (round 7)

The round-7 refuters (`wf_719ebe8b-8aa`) reviewed `34794744`, `e256c093` and
`d02c2995`. Each finding below was reproduced here before it was acted on.

- Quality: a leased row left integrity quality `Current`. The lease fix made
  it `Fail` with no hash, and the reporter counted as unreadable only a
  `Missing` row whose path is present. Task 3.4's Negative requires
  UNAVAILABLE or PARTIAL for an unreadable input. `report_integrity`
  (`headless/reporter.rs`) now also counts a `Fail` row with no hash on a
  regular file. A FIFO or device row stays `Current`: it fails by its type,
  whether or not it opened.
- R11.6: the lease rule ran in the TUI graph only (round 6). A shared case now
  runs it under both locks.
- R11.3: more shapes change exit, all fail-closed. Against `develop` and
  `42c3bcd3`: a file whose opens a fanotify listener denies with `EAGAIN`; a
  FIFO whose writer streams without end, which round 6 listed as a hang (row
  16); and, outside integrity, a registry or policies file under a lease taken
  again. Against `develop` only: a catalog file under such a lease. They are in
  the R11.3 list above and the table below.
- Record: several earlier claims were wrong or too broad; see the corrections
  at the end of this section.

The shared case `integrity_report_fails_closed_on_a_file_a_lease_holds_off`
(`tests/support/engine_cases.rs`) runs in `core_contracts` (TUI) and in
`engine_contracts` (Desktop), on Linux x86_64 and aarch64 only. It lists
`README.md` in a manifest and checks a first report: exit 0, one pass, quality
`Current`. It then takes a write lease on the file from a second thread,
through `fcntl` declared `extern "C"`, with SIGIO ignored. That thread gives
the lease up and takes a fresh one every 10 s, so no break that an open starts
reaches the 45 s default `lease-break-time`, at which the kernel downgrades or
removes the lease and lets the open through; the thread fails the test if an
`fcntl` call fails. The case so needs a `fs.lease-break-time` above 10 s and a
temporary directory whose filesystem supports leases; elsewhere it fails, never
passes. Under a 90 s bound, `ReportService::generate` must give exit 1, no
pass, one fail, a null `actual_hash` and integrity quality `Unavailable`. A run
takes about 46 s. An open that slips in between the thread's release and
retake fails the case, at the retake or at the last assertion; it cannot make
it pass.

| Criterion | Result | Evidence |
| --- | --- | --- |
| RED: the quality rule | FAIL as expected | On `d02c2995` with the new tests, the case failed at its last assertion: left `(1, 0, 1, Some(Null), Current)`, right `Unavailable` (exit, pass count, fail count, `actual_hash`, quality) |
| RED: the lease rule | FAIL as expected | With the new reporter, a call site that maps every open error to `Missing`, or a shared open that turns its last `WouldBlock` into `TimedOut`, made the case fail with left `(0, 0, 0, Some(Null), Unavailable)`. So did `ba72fede`, before the lease fix |
| What "not read to its end" leaves open | Mutant survives | A mutant that reads 64 KiB of a FIFO or device before `Fail` passes the shared special-file case and the CLI pin. Only a read to the end is caught |
| GREEN | PASS | DAC capabilities dropped. TUI: `core_contracts` 13 passed in each feature mode, the lease case in 46.2 s; `federation::integrity` and `headless::reporter` unit tests 26 passed; `integration_tests headless_reports` 15 passed. Desktop, toolchain 1.99.1, lock `ec550290`: `engine_contracts` 11 passed. `fmt --check` passes under editions 2021 and 2024, and `clippy --all-targets -D warnings` in both TUI modes and under the Desktop lock |

All RED runs used one scratch worktree and one target directory, apart from the
main checkout, checked out in turn; each log shows the crate compiled from that
worktree.

Report quality is not in the CLI JSON, so it was also probed at the public API:
a scratch crate calls `ReportService::generate` and was built against
`d02c2995` and against the final tree, each in its own target directory, with
capabilities dropped as above. `OTHER.md` is a second listed file that passes;
with both files intact, both builds give exit 0 and `Current`. Each cell gives
the exit code, the `README.md` row and integrity quality:

| `README.md` | `d02c2995` | Final tree |
| --- | --- | --- |
| Under a lease taken again, the only listed file | 1, `fail`, no hash, `Current` | 1, `fail`, no hash, `Unavailable` |
| Under that lease, beside `OTHER.md` | 1, `fail`, no hash, `Current` | 1, `fail`, no hash, `Partial` |
| A FIFO with no writer, or a symlink to `/dev/null`, beside `OTHER.md` | 1, `fail`, no hash, `Current` | the same |
| Unreadable, beside `OTHER.md` | 0, `missing`, `Partial` | the same |
| Absent, beside `OTHER.md` | 0, `missing`, `Current` | the same |

The lease runs took 46.4 to 46.5 s; the holder took the lease again 97 or 98
times, with no failure. The shared case pins `Unavailable`; `Partial` rests on this probe.

CLI probe of the headless report, with capabilities dropped as above. A second
process holds the lease or runs the fanotify listener; each run is killed at
100 s:

| Probe | `develop` | `42c3bcd3` | `49bb9d2c` and `ba72fede` | Final tree |
| --- | --- | --- | --- | --- |
| A tampered `README.md` under a lease taken again | 1, `fail`, with its hash | 1, `fail`, with its hash | 0, `missing`, after 47 s | 1, `fail`, no hash, after 47 s |
| The untampered `README.md` under that lease | 0, `pass` | 0, `pass` | 0, `missing`, after 47 s | 1, `fail`, no hash, after 47 s |
| The registry or policies file under that lease: the report, or `--validate-config` | 0 | 0 | 2, `could not open: Resource temporarily unavailable (os error 11)`, after 46 to 47 s | 2, the same |
| `catalog/asset-integrity.json` under that lease | 0, `pass` | 3, `asset-integrity.json not loaded`, after 47 s | 3, the same | 3, the same |
| `catalog/skills.json` under that lease (round 8) | 0, `pass` | 3, `could not open: Resource temporarily unavailable (os error 11)`, after 47 s | not run | 3, the same, and its integrity row fails, after 93 s |
| `README.md`, tampered or not, with every open denied `EAGAIN` by a fanotify listener | 0, `missing` | 0, `missing` | 0, `missing`, after 47 s | 1, `fail`, no hash, after 47 s |

Where no time is given, the run took under 2 s. The fanotify listener is a
permission listener (`FAN_CLASS_PRE_CONTENT`, which needs `CAP_SYS_ADMIN`) that
answers with `FAN_DENY_ERRNO` (Linux 6.14 and later). A lease holder must own
the file or have `CAP_LEASE`.

Every cell of the three CLI probe tables in this file (special files, the
round-6 lease table and this one) was run again in round 7 on fresh builds of
`develop` (`c8c6f97d`), `42c3bcd3`, `49bb9d2c`, `ba72fede` and the final tree,
each in its own target directory, as for the special-files table. Each result
matched the tables. `develop` gave the same exit and row as `42c3bcd3` in every
cell but the leased catalog files. The `catalog/skills.json` row was run in
round 8, on the same builds of `develop`, `42c3bcd3` and the final tree. The registry and
policies probes of the special-files round, before the first table, were not
run again.

Outside these tables, a FIFO at a catalog file was also probed on `develop`.
It differs, again because of `1da390e7`: a FIFO at `catalog/skills.json` hung
`develop` until it was killed at 15 s, and exits 3 at once on `42c3bcd3` and on
the final tree. A FIFO at `catalog/agents.json` fails workspace detection at
once, exit 2, on all three. No other shape outside the tables was probed on
`develop`.

Round 8, a refuter round on `24bc78e7`, `1f1584b3` and `d0d83fac`, found no
change to an exit code or a row. It found the stat window above, which affects
quality only, and it corrected comments and the record and added the
`/dev/null` quality pin above. RED: with the reporter's regular-file check
removed, the pin fails with `Partial`. GREEN, with capabilities dropped:
`report_service_contracts` and the TUI lease case (46.2 s) pass; Desktop
`engine_contracts` 11 passed; `fmt --check` and `clippy -D warnings` in both
TUI modes and under the Desktop lock pass.

Corrections to the record:

- `e256c093`'s message and this file said a listed device is "never read", and
  that a mutant that reads it before refusing it fails the shared case. Only a
  read to its end fails it. The code does not read a FIFO or device; the tests
  pin only that it is not read to its end.
- Round 6 listed a FIFO whose writer streams without end among the shapes that
  hung `42c3bcd3`. Its probe had a 3 GiB address-space limit but was killed at
  15 s, before memory ran out, which takes about 25 s with its writer, a shell
  loop of `cat`. Given 90 s, `42c3bcd3` reported `missing` once memory ran out,
  as for `/dev/zero`. It goes from exit 0 to exit 1 (row 16).
- The round-6 correction that the CLI pin has no FIFO row applies to
  `e80b0a39`'s message too, which said the pin fails when a FIFO or device is
  `Missing`.
- This file said rows 12 to 15 "were reproduced here on all three builds".
  Rows 12 to 14 on `42c3bcd3`, and row 13 and the pty case of row 14 on
  `49bb9d2c`, came only from the round-6 refuter's logs. Round 7 re-ran every
  cell.
- Round 6's row "CLI parity of the other shapes" rested on a log that was a
  byte copy of the `ba72fede` run (every line names that build), not a run of
  the fix, and its baseline workspace had no `README.md`, so the baseline
  repeated the absent case.
- `34794744`'s message and this file said registry and policy loads "already
  failed closed" under such a lease, "by the same code as before the fix".
  That held only against builds from `49bb9d2c` on: `develop` and `42c3bcd3`
  exit 0 there. The message also said a shared case would need "a libc
  dev-dependency"; a raw `extern "C"` declaration needs none.
- This file and evals/task-3.4.md recorded, unchanged, that a
  leased row leaves quality `Current`. That contradicted task 3.4's Negative,
  and this round fixes it.
- `42c3bcd3`, the baseline of the special-file and round-6 lease tables, is not
  the merge base. It is a
  commit of this PR, 65 commits after `develop` (`c8c6f97d`).
  `federation/integrity.rs` and `policy/parser.rs` are the same on both;
  `federation/registry.rs`, `headless/reporter.rs` and `catalog/loader.rs`
  differ. Round 7 adds `develop` to the probes. Catalog files are where the two
  differ (a leased one, and a FIFO at `catalog/skills.json`): `1da390e7`,
  earlier in this PR, made the catalog reader's open non-blocking and checked
  its type.
- Round 7 said each of its builds had a worktree and target directory that no
  other tree used, and that each RED run had its own. Each build had its own
  target directory, but `49bb9d2c`, `ba72fede` and the RED runs shared one
  scratch worktree, checked out in turn, and the final tree was built
  incrementally in the main checkout. Each log names the tree it compiled, so
  the results stand.
- This file, `tasks.md` and evals/task-3.2.md named only
  `catalog/asset-integrity.json` as a leased catalog file that exits 3. Any
  catalog file the report loads does (round 8 probed `catalog/skills.json`).

## Owner decision (2026-12-11)

The owner approved the specific R11.3 fail-closed compatibility changes
enumerated in this file, including the round-8 catalog-file disclosures (a
catalog file the report loads, under a lease taken again, exits 3; a FIFO at
`catalog/skills.json` exits 3 at once). PR #255's decision table lists them as
rows 4 and 26. This approves those enumerated changes only. It is not a
blanket waiver of R11.3: the CLI flags, the machine-readable report schemas and
every compatibility behavior not listed here stay as they were. The same
decision amended task 3.3's Positive (see `tasks.md`).

The roughly 93 s that a leased catalog file also listed for integrity takes
(two opens, each waiting out about 46 s of lease retries) is recorded as a
non-blocking performance follow-up and is not optimized here.

This is shared-engine evidence on Linux x86_64 only; the full task stays
unchecked.
