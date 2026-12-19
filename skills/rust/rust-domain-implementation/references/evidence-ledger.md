# Evidence ledger — rust-domain-implementation

Every material upstream claim in this skill cites one row below as `[RS-DIMP-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Reference, std and Cargo pages describe the current stable toolchain; the
std pages were read for Rust 1.100.1 and the primitive-integer pages from the rendered HTML.
Re-check version-dependent rows against the project's pinned toolchain. Serialization-library
behaviour (serde and others) is not on this board's source allowlist and has no row here.
Where it appears it is labelled design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-DIMP-E01 | i64::checked_add, checked_sub and checked_mul compute the operation and return None if overflow occurred | <https://doc.rust-lang.org/std/primitive.i64.html> | checked_add; checked_sub; checked_mul | 2026-12-18 | VERIFIED |
| RS-DIMP-E02 | i64::checked_div returns None if the divisor is zero or the division overflows (i64::MIN / -1) | <https://doc.rust-lang.org/std/primitive.i64.html> | checked_div | 2026-12-18 | VERIFIED |
| RS-DIMP-E03 | i64::checked_neg and checked_abs return None when self is MIN | <https://doc.rust-lang.org/std/primitive.i64.html> | checked_neg; checked_abs | 2026-12-18 | VERIFIED |
| RS-DIMP-E04 | Integer operators panic when they overflow in debug mode; the -C debug-assertions and -C overflow-checks flags control this more directly | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Overflow | 2026-12-18 | VERIFIED |
| RS-DIMP-E05 | Signed MIN divided or remaindered by -1 is overflow and is checked even when -C overflow-checks is disabled | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Overflow | 2026-12-18 | VERIFIED |
| RS-DIMP-E06 | Default Cargo profiles: dev sets overflow-checks = true and release sets overflow-checks = false; the test profile (used by cargo test) inherits dev, bench inherits release, and --release selects the release profile | <https://doc.rust-lang.org/cargo/reference/profiles.html> | Default profiles; Profile selection | 2026-12-18 | VERIFIED |
| RS-DIMP-E07 | An as cast from a larger integer type to a smaller one truncates | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Numeric cast | 2026-12-18 | VERIFIED |
| RS-DIMP-E08 | An as cast from float to integer rounds toward zero, maps NaN to 0, and saturates out-of-range values to the integer type's minimum or maximum | <https://doc.rust-lang.org/reference/expressions/operator-expr.html> | Numeric cast | 2026-12-18 | VERIFIED |
| RS-DIMP-E09 | i64::div_euclid returns q with self = q * rhs + r and 0 <= r < abs(rhs) (the result is rounded so that self >= q * rhs); rem_euclid returns that non-negative r and panics if rhs is zero or if self is MIN and rhs is -1, regardless of the overflow-checks flag | <https://doc.rust-lang.org/std/primitive.i64.html> | div_euclid; rem_euclid | 2026-12-18 | VERIFIED |
| RS-DIMP-E10 | u64::div_ceil rounds the quotient toward positive infinity and panics if the divisor is zero | <https://doc.rust-lang.org/std/primitive.u64.html> | div_ceil | 2026-12-18 | VERIFIED |
| RS-DIMP-E11 | u64::to_le_bytes returns the integer's representation as a little-endian byte array and u64::from_le_bytes reads one back | <https://doc.rust-lang.org/std/primitive.u64.html> | to_le_bytes; from_le_bytes | 2026-12-18 | VERIFIED |
| RS-DIMP-E12 | to_ne_bytes uses the platform's native endianness, and the documentation says portable code should use to_be_bytes or to_le_bytes instead | <https://doc.rust-lang.org/std/primitive.u64.html> | to_ne_bytes | 2026-12-18 | VERIFIED |
