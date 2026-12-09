# Evidence ledger — rust-maestro

Every upstream claim in this skill cites one row below as `[RS-MAE-Exx]`. Routing and synthesis
rules themselves are board-local policy (design judgment) and carry no ledger row.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means documentation verification,
not a behavioural test.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-MAE-E01 | Safe Rust guarantees the absence of data races but does not prevent general race conditions; deadlock under incorrect synchronization is considered safe | <https://doc.rust-lang.org/nomicon/races.html> | Data Races and Race Conditions | 2026-12-08 | VERIFIED |
| RS-MAE-E02 | Cargo compiles a package's build script into an executable and runs it just before building the package; it may perform any number of tasks | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | Life Cycle of a Build Script | 2026-12-08 | VERIFIED |
