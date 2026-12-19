# Evidence ledger — rust-persistence-implementation

Every material upstream claim in this skill cites one row below as `[RS-PIMP-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. The std pages describe the current stable toolchain; the std pages were
read for Rust 1.100.1 and the primitive-integer page was read from the rendered HTML.
Re-check version-dependent rows against the project's pinned toolchain. Storage-engine,
database, serialization-library and provider behaviour are not on this board's source
allowlist and have no row here. Where they appear they are labelled design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-PIMP-E01 | OpenOptions::create_new is atomic: it avoids the race where another process creates the file between an existence check and the creation (a TOCTOU race condition) | <https://doc.rust-lang.org/std/fs/struct.OpenOptions.html> | create_new | 2026-12-18 | VERIFIED |
| RS-PIMP-E02 | With create_new, no file (including a dangling symlink) may exist at the target; if the call succeeds the returned file is guaranteed to be new, otherwise it fails with AlreadyExists or another error; create and truncate are ignored; write or append access is required | <https://doc.rust-lang.org/std/fs/struct.OpenOptions.html> | create_new | 2026-12-18 | VERIFIED |
| RS-PIMP-E03 | fs::rename renames a file or directory, replacing the original file if the destination already exists, and does not work when the new name is on a different mount point | <https://doc.rust-lang.org/std/fs/fn.rename.html> | Description; Errors | 2026-12-18 | VERIFIED |
| RS-PIMP-E04 | fs::rename behaviour is platform specific (Unix rename; MoveFileExW with a fallback on Windows): when the destination exists, directory/non-directory combinations that work on one platform may fail on another, and the documentation says this may change in the future | <https://doc.rust-lang.org/std/fs/fn.rename.html> | Platform-specific behavior | 2026-12-18 | VERIFIED |
| RS-PIMP-E05 | File::sync_all attempts to sync all OS-internal file content and metadata to disk, can surface errors that dropping a File would ignore, and is generally more expensive than closing by drop | <https://doc.rust-lang.org/std/fs/struct.File.html> | sync_all | 2026-12-18 | VERIFIED |
| RS-PIMP-E06 | File::sync_data is similar to sync_all but might not synchronize file metadata, and some platforms may implement it in terms of sync_all | <https://doc.rust-lang.org/std/fs/struct.File.html> | sync_data | 2026-12-18 | VERIFIED |
| RS-PIMP-E07 | DefaultHasher's internal algorithm is not specified, and it and its hashes should not be relied upon over releases | <https://doc.rust-lang.org/std/hash/struct.DefaultHasher.html> | Struct DefaultHasher (Rust 1.100.1) | 2026-12-18 | VERIFIED |
| RS-PIMP-E08 | u64::to_le_bytes returns the integer's memory representation as a byte array in little-endian byte order; u64::from_le_bytes is its inverse | <https://doc.rust-lang.org/std/primitive.u64.html> | to_le_bytes; from_le_bytes | 2026-12-18 | VERIFIED |
| RS-PIMP-E09 | to_ne_bytes uses the platform's native endianness, and the documentation says portable code should use to_be_bytes or to_le_bytes instead | <https://doc.rust-lang.org/std/primitive.u64.html> | to_ne_bytes | 2026-12-18 | VERIFIED |
