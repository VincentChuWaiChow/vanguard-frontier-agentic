# Evidence ledger — rust-performance-economics

Every material upstream claim in this skill cites one row below as `[RS-PRF-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. The Rust Performance Book is a community book, not a normative
specification: its rows support benchmarking *method* only, never a speed-up figure. Cargo
and std pages describe the current stable toolchain (the std page read was for Rust 1.100.1).
Re-check them against the project's pinned toolchain.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-PRF-E01 | Benchmarking needs workloads that represent realistic usage; real-world inputs are best, while microbenchmarks and stress tests are useful in moderation | <https://nnethercote.github.io/perf-book/benchmarking.html> | Benchmarking | 2026-12-08 | VERIFIED |
| RS-PRF-E02 | Wall time can suffer from high variance because tiny memory-layout changes cause significant but ephemeral fluctuations; lower-variance metrics such as cycles or instruction counts may be a reasonable alternative | <https://nnethercote.github.io/perf-book/benchmarking.html> | Benchmarking | 2026-12-08 | VERIFIED |
| RS-PRF-E03 | Dev builds are the default and are not optimized; for high performance use a release build, which omits debug assertions and integer overflow checks | <https://nnethercote.github.io/perf-book/build-configuration.html> | Release Builds | 2026-12-08 | VERIFIED |
| RS-PRF-E04 | Most build configuration choices improve some characteristics while worsening others, and performance-related choices should be validated with benchmarking | <https://nnethercote.github.io/perf-book/build-configuration.html> | Build Configuration | 2026-12-08 | VERIFIED |
| RS-PRF-E05 | The default release profile sets opt-level 3, debug-assertions false, overflow-checks false, lto false, and codegen-units 16; the bench profile inherits release and the test profile inherits dev | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Default profiles | 2026-12-08 | VERIFIED |
| RS-PRF-E06 | Cargo reads profile settings only from the workspace-root manifest and ignores them in dependencies; a profile in a config file or environment variable overrides Cargo.toml | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Profiles | 2026-12-08 | VERIFIED |
| RS-PRF-E07 | Dependencies are built with the union of features enabled on them, and building several workspace packages in one invocation unifies their dependencies' features; avoiding that needs separate cargo invocations | <https://doc.rust-lang.org/cargo/reference/resolver.html> | Features | 2026-12-08 | VERIFIED |
| RS-PRF-E08 | black_box is provided only on a best-effort basis and cannot be relied on for correctness, but can generally be relied upon for benchmarking to keep the compiler from optimizing away test code | <https://doc.rust-lang.org/std/hint/fn.black_box.html> | Function black_box | 2026-12-08 | VERIFIED |
| RS-PRF-E09 | Calling slice get_unchecked with an out-of-bounds index is undefined behavior even if the resulting reference is not used | <https://doc.rust-lang.org/std/primitive.slice.html> | get_unchecked; Safety | 2026-12-08 | VERIFIED |
| RS-PRF-E10 | Unsafe code is sound only if no safe code interacting with it can trigger undefined behaviour, and ensuring this is the unsafe author's responsibility | <https://doc.rust-lang.org/reference/behavior-considered-undefined.html> | Behavior considered undefined | 2026-12-08 | VERIFIED |
| RS-PRF-E11 | Rust's built-in benchmark tests use unstable features and only work on nightly Rust; Criterion and Divan are more sophisticated alternatives | <https://nnethercote.github.io/perf-book/benchmarking.html> | Benchmarking | 2026-12-08 | VERIFIED |
