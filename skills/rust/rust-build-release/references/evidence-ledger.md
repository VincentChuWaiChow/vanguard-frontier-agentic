# Evidence ledger — rust-build-release

Every material upstream claim in this skill cites one row below as `[RS-BLD-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Cargo Book rows were read from the current (floating) documentation and
describe current Cargo. Re-check them against the toolchain the project pins. SLSA rows cite
spec v1.2. CI-provider documentation is not on the allow-list, so no row covers it, and every
statement about CI triggers, caches, or tokens is design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-BLD-E01 | cargo check compiles without final code generation, so some diagnostics emitted only during code generation are not reported | <https://doc.rust-lang.org/cargo/commands/cargo-check.html> | DESCRIPTION | 2026-12-08 | VERIFIED |
| RS-BLD-E02 | Under resolver 3 the fallback policy prefers dependencies with a compatible rust-version, but if none matches the requirement the resolver picks an incompatible version without error; the resolver setting is workspace-global and read from the top level | <https://doc.rust-lang.org/cargo/reference/resolver.html> | Rust version; Resolver versions | 2026-12-08 | VERIFIED |
| RS-BLD-E03 | resolver.incompatible-rust-versions accepts allow or fallback, can be overridden by --ignore-rust-version or cargo update --precise, and fallback is respected as of Cargo 1.84 | <https://doc.rust-lang.org/cargo/reference/config.html> | resolver.incompatible-rust-versions | 2026-12-08 | VERIFIED |
| RS-BLD-E04 | Features unify across the graph and should be additive; mutually exclusive features should be avoided or guarded with compile_error!; full coverage needs exponentially many configurations; tests run only the default feature set by default | <https://doc.rust-lang.org/cargo/reference/features.html> | Feature unification; Mutually exclusive features | 2026-12-08 | VERIFIED |
| RS-BLD-E05 | rust-version states the supported toolchain; Cargo reports compiling on an older toolchain as an error unless --ignore-rust-version; its support expectations include verification by automated testing and are general expectations, not guarantees | <https://doc.rust-lang.org/cargo/reference/rust-version.html> | Rust Version; Support Expectations | 2026-12-08 | VERIFIED |
| RS-BLD-E06 | The Cargo guide recommends verifying rust-version in CI and its example uses cargo hack check, because most contributor issues are API availability rather than behaviour | <https://doc.rust-lang.org/cargo/guide/continuous-integration.html> | Verifying rust-version | 2026-12-08 | VERIFIED |
| RS-BLD-E07 | --locked asserts the same dependencies and versions as the existing Cargo.lock and errors if the lock file is missing or would change; --offline may resolve differently | <https://doc.rust-lang.org/cargo/commands/cargo-build.html> | Manifest Options | 2026-12-08 | VERIFIED |
| RS-BLD-E08 | Cargo compiles a package's build script into an executable and runs it just before building the package; it may perform any number of tasks | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | Build Scripts | 2026-12-08 | VERIFIED |
| RS-BLD-E09 | rerun-if-changed uses only file modification times; with no rerun-if instruction Cargo rescans the package; OUT_DIR is not cleaned between builds | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | Change Detection; rerun-if-changed; OUT_DIR | 2026-12-08 | VERIFIED |
| RS-BLD-E10 | A package with the links key must have a build script that links the native library; -sys packages often probe the system for the library before building it from source | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | The links Manifest Key; -sys Packages | 2026-12-08 | VERIFIED |
| RS-BLD-E11 | cargo package --list prints included files; cargo package extracts and rebuilds the .crate from a pristine state, checks build scripts did not modify sources, and always includes Cargo.lock | <https://doc.rust-lang.org/cargo/commands/cargo-package.html> | DESCRIPTION; Package Options | 2026-12-08 | VERIFIED |
| RS-BLD-E12 | The .cargo_vcs_info.json in a packaged crate is a best-effort snapshot; its provenance is not verified and the tarball source is not guaranteed to match it | <https://doc.rust-lang.org/cargo/commands/cargo-package.html> | .cargo_vcs_info.json format | 2026-12-08 | VERIFIED |
| RS-BLD-E13 | Verifying provenance checks builder identity against a trusted builder map, the envelope signature, subject digest, predicateType, expected buildType and externalParameters with unrecognised parameters failing, and the canonical source repository | <https://slsa.dev/spec/v1.2/verifying-artifacts> | How to verify; Check expectations | 2026-12-08 | VERIFIED |
| RS-BLD-E14 | SLSA Build L3 requires signing secrets inaccessible to user-defined build steps, no influence between builds, and no cache poisoning, and is limited to ensuring a well-intentioned build runs securely | <https://slsa.dev/spec/v1.2/build-requirements> | Build platform requirements; Isolated | 2026-12-08 | VERIFIED |
