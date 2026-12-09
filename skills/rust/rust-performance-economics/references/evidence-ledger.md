# Evidence ledger — rust-performance-economics

Every material upstream claim in this skill cites one row below as `[RS-PRF-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. The Rust Performance Book is a community book, not a normative
specification: its rows support benchmarking *method* only, never a speed-up figure or a
fact about Cargo or rustc behaviour (those rows cite the Cargo book). Cargo
and std pages describe the current stable toolchain (the std page read was for Rust 1.100.1).
Re-check them against the project's pinned toolchain.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-PRF-E01 | Community guidance (Rust Performance Book, not normative) recommends benchmarking with workloads that represent realistic usage; real-world inputs are best, while microbenchmarks and stress tests are useful in moderation | <https://nnethercote.github.io/perf-book/benchmarking.html> | Benchmarking | 2026-12-09 | VERIFIED |
| RS-PRF-E02 | Community guidance (Rust Performance Book, not normative) notes that wall time can suffer from high variance because tiny memory-layout changes cause significant but ephemeral fluctuations, and suggests lower-variance metrics such as cycles or instruction counts as a possible alternative | <https://nnethercote.github.io/perf-book/benchmarking.html> | Benchmarking | 2026-12-09 | VERIFIED |
| RS-PRF-E03 | Cargo's dev profile is the default for `cargo build`/`run`/`check` and defaults to opt-level 0, debug-assertions true, overflow-checks true; the release profile (used with `--release`, and the default for `cargo install`) is the optimized profile and defaults to opt-level 3, debug-assertions false, overflow-checks false | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Default profiles (dev; release); Profile selection | 2026-12-09 | VERIFIED |
| RS-PRF-E04 | Cargo documents that higher `opt-level` may produce faster code at the expense of longer compile times and that there may be surprising results (e.g. level 3 being slower than 2), recommending experimentation with different levels and re-evaluation over time; LTO can produce better optimized code at the cost of longer linking time; more codegen units allow more of a crate to be processed in parallel, possibly reducing compile time, but may produce slower code | <https://doc.rust-lang.org/cargo/reference/profiles.html> | opt-level; lto; codegen-units | 2026-12-09 | VERIFIED |
| RS-PRF-E05 | The default release profile sets opt-level 3, debug-assertions false, overflow-checks false, lto false, and codegen-units 16; the bench profile inherits release and the test profile inherits dev | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Default profiles | 2026-12-09 | VERIFIED |
| RS-PRF-E06 | Cargo reads profile settings only from the workspace-root manifest and ignores them in dependencies; a profile in a config file or environment variable overrides Cargo.toml | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Profiles | 2026-12-09 | VERIFIED |
| RS-PRF-E07 | Dependencies are built with the union of features enabled on them, and building several workspace packages in one invocation unifies their dependencies' features; avoiding that needs separate cargo invocations | <https://doc.rust-lang.org/cargo/reference/resolver.html> | Features | 2026-12-08 | VERIFIED |
| RS-PRF-E08 | black_box is provided only on a best-effort basis and cannot be relied on for correctness, but can generally be relied upon for benchmarking to keep the compiler from optimizing away test code | <https://doc.rust-lang.org/std/hint/fn.black_box.html> | Function black_box | 2026-12-08 | VERIFIED |
| RS-PRF-E09 | Calling slice get_unchecked with an out-of-bounds index is undefined behavior even if the resulting reference is not used | <https://doc.rust-lang.org/std/primitive.slice.html> | get_unchecked; Safety | 2026-12-08 | VERIFIED |
| RS-PRF-E10 | Unsafe code is sound only if no safe code interacting with it can trigger undefined behaviour, and ensuring this is the unsafe author's responsibility | <https://doc.rust-lang.org/reference/behavior-considered-undefined.html> | Behavior considered undefined | 2026-12-08 | VERIFIED |
| RS-PRF-E11 | Cargo documents that the `#[bench]` attribute (libtest's built-in benchmarking) is unstable and only available on the nightly channel, and that crates.io packages such as Criterion may help run benchmarks on the stable channel | <https://doc.rust-lang.org/cargo/commands/cargo-bench.html> | Description | 2026-12-09 | VERIFIED |
