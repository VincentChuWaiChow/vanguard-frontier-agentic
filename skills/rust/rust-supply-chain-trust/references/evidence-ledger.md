# Evidence ledger — rust-supply-chain-trust

Every material upstream claim in this skill cites one row below as `[RS-SCT-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Cargo Book and cargo-vet book rows were read from the current (floating)
documentation. Re-check them against the toolchain and cargo-vet version the project uses.
RustSec, `cargo audit`, and `cargo deny` documentation is not on the allow-list, so the skill
cites no row for them and labels every statement about them as design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-SCT-E01 | Cargo compiles a package's build script into an executable and runs it just before building the package; it may perform any number of tasks | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | Build Scripts | 2026-12-08 | VERIFIED |
| RS-SCT-E02 | Build scripts should not modify files outside OUT_DIR, and Cargo does not clean OUT_DIR between builds | <https://doc.rust-lang.org/cargo/reference/build-scripts.html> | Outputs of the Build Script; OUT_DIR | 2026-12-08 | VERIFIED |
| RS-SCT-E03 | Procedural macros run during compilation with the same resources as the compiler, including file access, and so share the security concerns of build scripts | <https://doc.rust-lang.org/reference/procedural-macros.html> | Procedural Macros | 2026-12-08 | VERIFIED |
| RS-SCT-E04 | Features are unified across the dependency graph, so a dependency is built with the union of all features enabled on it; features should be additive | <https://doc.rust-lang.org/cargo/reference/features.html> | Feature unification | 2026-12-08 | VERIFIED |
| RS-SCT-E05 | With feature resolver version 2, build-dependencies and proc-macros do not share features with normal dependencies | <https://doc.rust-lang.org/cargo/reference/features.html> | Feature resolver version 2 | 2026-12-08 | VERIFIED |
| RS-SCT-E06 | cargo tree -e features -i on a package inverts the tree to show how features flow into that package and which package enabled each | <https://doc.rust-lang.org/cargo/reference/features.html> | Inspecting resolved features | 2026-12-08 | VERIFIED |
| RS-SCT-E07 | A git dependency given only a URL uses the latest commit on the default branch; Cargo locks the commit in Cargo.lock and checks for updates only on cargo update | <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html> | Specifying dependencies from git repositories | 2026-12-08 | VERIFIED |
| RS-SCT-E08 | A patch section overrides dependencies with other copies, applies transitively, is read only from the workspace root manifest, and replaces an existing version of the same crate | <https://doc.rust-lang.org/cargo/reference/overriding-dependencies.html> | The patch section | 2026-12-08 | VERIFIED |
| RS-SCT-E09 | The .cargo_vcs_info.json in a packaged crate is a best-effort snapshot; its provenance is not verified and the tarball source is not guaranteed to match it | <https://doc.rust-lang.org/cargo/commands/cargo-package.html> | DESCRIPTION; .cargo_vcs_info.json format | 2026-12-08 | VERIFIED |
| RS-SCT-E10 | cargo vet init does not require auditing existing dependencies and adds them to exemptions; audits from another organisation are fetched only after it is explicitly added to the trusted set | <https://mozilla.github.io/cargo-vet/how-it-works.html> | How it Works | 2026-12-08 | VERIFIED |
| RS-SCT-E11 | Init exempts all existing dependencies to reach green quickly; cargo vet suggest helps ratchet exemptions down; there is no transitive trust between imported organisations | <https://mozilla.github.io/cargo-vet/faq.html> | FAQ | 2026-12-08 | VERIFIED |
| RS-SCT-E12 | cargo-vet enforces audits only for crates.io dependencies; root, path, git, and custom-registry nodes are trusted and non-auditable; a same-name crates.io crate requires an audit-as-crates-io policy | <https://mozilla.github.io/cargo-vet/first-party-code.html> | First-Party Code | 2026-12-08 | VERIFIED |
| RS-SCT-E13 | The exemptions table lists crates used despite missing required audits; the policy table sets audit requirements; imports support exclude; unmapped imported criteria are discarded | <https://mozilla.github.io/cargo-vet/config.html> | Configuration | 2026-12-08 | VERIFIED |
| RS-SCT-E14 | safe-to-run covers compiling and running on a workstation or in automation; safe-to-deploy covers production exposure to untrusted input, implies safe-to-run, and does not require a full logic review | <https://mozilla.github.io/cargo-vet/built-in-criteria.html> | Built-In Criteria | 2026-12-08 | VERIFIED |
