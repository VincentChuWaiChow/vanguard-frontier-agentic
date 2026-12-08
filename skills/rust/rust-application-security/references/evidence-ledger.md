# Evidence ledger — rust-application-security

Every material upstream claim in this skill cites one row below as `[RS-SEC-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
penetration test. Standard-library rows describe current `std`; re-check them against the
project's toolchain when a conclusion depends on platform-specific wording. Tokio rows were read
from `docs.rs/tokio/latest` (floating) and must be re-checked against the locked version. Web
framework, serde, regex, and HTTP-client behaviour is deliberately absent: those crates' docs
are not allow-listed sources here, so the references treat such statements as design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-SEC-E01 | Path::join adjoins a path to self, and if the joined path is absolute it replaces the current path; Windows adds prefix and root special cases | <https://doc.rust-lang.org/std/path/struct.Path.html> | join | 2026-12-08 | VERIFIED |
| RS-SEC-E02 | Path::components does not normalize parent-directory components, so a/c and a/b/../c are distinct because b may be a symbolic link | <https://doc.rust-lang.org/std/path/struct.Path.html> | components | 2026-12-08 | VERIFIED |
| RS-SEC-E03 | Path::starts_with determines whether base is a prefix of self and only considers whole path components to match | <https://doc.rust-lang.org/std/path/struct.Path.html> | starts_with | 2026-12-08 | VERIFIED |
| RS-SEC-E04 | std::fs::canonicalize returns the canonical absolute form with intermediate components normalized and symbolic links resolved, and errors if the path does not exist | <https://doc.rust-lang.org/std/fs/fn.canonicalize.html> | Function canonicalize; Errors | 2026-12-08 | VERIFIED |
| RS-SEC-E05 | A Command argument is not passed through a shell but given literally to the program, so quotes, escapes, word splitting, globs, and variable substitution have no effect | <https://doc.rust-lang.org/std/process/struct.Command.html> | arg | 2026-12-08 | VERIFIED |
| RS-SEC-E06 | On Windows, cmd.exe and .bat files decode arguments non-standardly and are vulnerable to malicious input; with cmd.exe a malicious argument can potentially run arbitrary shell commands | <https://doc.rust-lang.org/std/process/struct.Command.html> | arg; Windows | 2026-12-08 | VERIFIED |
| RS-SEC-E07 | When the program is not an absolute path Command searches PATH in an OS-defined way, and, on Unix, the docs recommend an absolute path or an explicitly set PATH to avoid surprises when modifying the child's environment | <https://doc.rust-lang.org/std/process/struct.Command.html> | new; Platform-specific behavior | 2026-12-08 | VERIFIED |
| RS-SEC-E08 | A derived Debug for a struct prints the struct name followed by every field name and its Debug value, and derived Debug formats are not stable | <https://doc.rust-lang.org/std/fmt/trait.Debug.html> | Trait Debug | 2026-12-08 | VERIFIED |
| RS-SEC-E09 | Read::take returns an adapter that reads at most limit bytes and then always returns EOF as Ok(0) | <https://doc.rust-lang.org/std/io/trait.Read.html> | take | 2026-12-08 | VERIFIED |
| RS-SEC-E10 | Safe Rust prevents data races but not general race conditions; incorrect synchronization producing nonsensical results is considered safe | <https://doc.rust-lang.org/nomicon/races.html> | Data Races and Race Conditions | 2026-12-08 | VERIFIED |
| RS-SEC-E11 | An unbounded mpsc send always succeeds while the receiver is open, buffers arbitrarily, and can run the process out of memory, aborting it | <https://docs.rs/tokio/latest/tokio/sync/mpsc/fn.unbounded_channel.html> | Function unbounded_channel | 2026-12-08 | VERIFIED |
| RS-SEC-E12 | Tokio timeout polls the wrapped future before checking the deadline, so a future that does not yield can complete past the timeout without an error | <https://docs.rs/tokio/latest/tokio/time/fn.timeout.html> | Function timeout | 2026-12-08 | VERIFIED |
