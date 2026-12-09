# Evidence ledger — rust-domain-api-correctness

Every material upstream claim in this skill cites one row below as `[RS-DOM-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Reference, std, and Cargo pages describe the current stable toolchain; the
std page read was for Rust 1.100.1. Re-check version-dependent rows against the project's
pinned toolchain. Serialization-library behaviour (serde and others) is not on this board's
source allowlist and has no row here. Where it appears, it is labelled design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-DOM-E01 | Arithmetic overflow is a programmer error; with debug assertions enabled implementations must panic on overflow, while other builds may panic or silently wrap using two's complement at the implementation's discretion | <https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html> | Integer overflow | 2026-12-08 | VERIFIED |
| RS-DOM-E02 | Integer operators panic on overflow when compiled in debug mode, controlled by -C debug-assertions and -C overflow-checks; signed MIN divided or remaindered by -1 is checked even with overflow-checks disabled | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Overflow | 2026-12-08 | VERIFIED |
| RS-DOM-E03 | Default Cargo profiles set overflow-checks = true for dev and overflow-checks = false for release; the test profile inherits dev and the bench profile inherits release | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Default profiles | 2026-12-08 | VERIFIED |
| RS-DOM-E04 | An as cast from a larger integer type to a smaller one truncates | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Numeric cast | 2026-12-08 | VERIFIED |
| RS-DOM-E05 | An as cast from float to integer rounds toward zero, maps NaN to 0, and saturates values outside the integer range to its minimum or maximum | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Numeric cast | 2026-12-08 | VERIFIED |
| RS-DOM-E06 | u64::checked_add computes self + rhs and returns None if overflow occurred | <https://doc.rust-lang.org/std/primitive.u64.html> | checked_add | 2026-12-08 | VERIFIED |
| RS-DOM-E07 | non_exhaustive has no effect within the defining crate. Outside it, non_exhaustive structs and variants cannot be constructed: there is no struct expression, and unit/tuple constructors are at most pub(crate). Values of a non_exhaustive enum can still be constructed. Patterns on a non_exhaustive struct or variant need `..`, and a match on a non_exhaustive enum needs a wildcard arm | <https://doc.rust-lang.org/reference/attributes/type_system.html> | The non_exhaustive attribute | 2026-12-08 | VERIFIED |
| RS-DOM-E08 | Adding a new variant to an enum without non_exhaustive is a major change; the mitigation is to mark the enum non_exhaustive when it is introduced | <https://doc.rust-lang.org/cargo/reference/semver.html> | Major: adding new enum variants (without non_exhaustive) | 2026-12-08 | VERIFIED |
| RS-DOM-E09 | Adding non_exhaustive to an existing enum, variant, or struct with no private fields is a major change | <https://doc.rust-lang.org/cargo/reference/semver.html> | Major: adding non_exhaustive to an existing enum, variant, or struct with no private fields | 2026-12-08 | VERIFIED |
| RS-DOM-E10 | Renaming, moving, or removing any public item is major; adding a public field to a struct with no private field is major; adding or removing private fields when at least one already exists is minor | <https://doc.rust-lang.org/cargo/reference/semver.html> | API compatibility: Items and Structs | 2026-12-08 | VERIFIED |
| RS-DOM-E11 | The SemVer guide is guidelines rather than hard rules, focuses mostly on changes that make a build fail, and leaves runtime behaviour changes to maintainer judgment | <https://doc.rust-lang.org/cargo/reference/semver.html> | SemVer Compatibility; Change categories | 2026-12-08 | VERIFIED |
| RS-DOM-E12 | For 0.y.z releases a change in y can be treated as major and a change in z as minor (Cargo treats only the left-most non-zero component as incompatible), and 0.0.z releases are always major changes | <https://doc.rust-lang.org/cargo/reference/semver.html> | Change categories | 2026-12-08 | VERIFIED |
| RS-DOM-E13 | Breaking a logical constraint imposed by safe code is not undefined behaviour but may cause panics, incorrect results, aborts, or non-termination, and may differ between runs, builds, or kinds of build | <https://doc.rust-lang.org/reference/behavior-not-considered-unsafe.html> | Logic errors | 2026-12-08 | VERIFIED |
| RS-DOM-E14 | Adding a defaulted trait item is classified possibly-breaking because it can cause a compile error such as a method-name ambiguity with another trait | <https://doc.rust-lang.org/cargo/reference/semver.html> | Possibly-breaking: adding a defaulted trait item | 2026-12-08 | VERIFIED |
| RS-DOM-E15 | Yanking stops Cargo from selecting a version for new resolutions without a pre-existing lockfile, but existing lock files and direct downloads are not affected | <https://doc.rust-lang.org/cargo/commands/cargo-yank.html> | Description | 2026-12-08 | VERIFIED |
