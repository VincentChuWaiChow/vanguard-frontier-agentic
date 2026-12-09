# Evidence ledger — rust-architecture-evolution

Every material upstream claim in this skill cites one row below as `[RS-ARC-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Cargo and Reference pages describe the current stable toolchain. Re-check
version-dependent rows against the project's pinned toolchain. Most of this skill is design
judgment. These rows cover only the Rust and Cargo facts that change an architecture decision.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-ARC-E01 | All packages in a workspace share a common Cargo.lock file and a common output directory in the workspace root | <https://doc.rust-lang.org/cargo/reference/workspaces.html> | Workspaces | 2026-12-08 | VERIFIED |
| RS-ARC-E02 | The resolver version is a global option for the entire workspace taken from the top-level package only; resolver 3 is the edition 2024 default and requires Rust 1.84 or later | <https://doc.rust-lang.org/cargo/reference/resolver.html> | Resolver versions | 2026-12-08 | VERIFIED |
| RS-ARC-E03 | Dependencies are compiled with the union of all features enabled on them, and building several workspace members in one invocation unifies their dependencies' features; with resolver "2" or later, features are not unified across build-dependencies/proc-macros and normal dependencies, for target-specific dependencies of targets not being built, or for dev-dependencies unless they are being built | <https://doc.rust-lang.org/cargo/reference/resolver.html> | Features; Feature resolver version 2 | 2026-12-08 | VERIFIED |
| RS-ARC-E04 | Cargo reads profile settings only from the workspace-root manifest; profile settings defined in dependencies are ignored | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Profiles | 2026-12-08 | VERIFIED |
| RS-ARC-E05 | Each crate chooses its edition in Cargo.toml, and crates in one edition must seamlessly interoperate with crates compiled with other editions | <https://doc.rust-lang.org/edition-guide/editions/index.html> | What are editions? | 2026-12-08 | VERIFIED |
| RS-ARC-E06 | With panic=unwind a Rust panic reaching a non-unwinding C ABI boundary aborts the process, and a foreign unwind entering through a non-unwinding ABI is undefined behaviour | <https://doc.rust-lang.org/reference/items/functions.html> | Unwinding | 2026-12-08 | VERIFIED |
| RS-ARC-E07 | Unsafe code is sound only if no safe code interacting with it can trigger undefined behaviour, and ensuring this is the unsafe author's responsibility | <https://doc.rust-lang.org/reference/behavior-considered-undefined.html> | Behavior considered undefined | 2026-12-08 | VERIFIED |
| RS-ARC-E08 | Cargo compiles a package's build script into an executable and runs it just before building the package; it may perform any number of tasks | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | Build Scripts | 2026-12-08 | VERIFIED |
