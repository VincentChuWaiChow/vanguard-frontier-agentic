# Result 04: Context7 and primary-source checks (Sonnet + Haiku fetch)

Retrieved 2026-12-17. Context7 served `/websites/rs_tokio` (no version shown); docs.rs
"latest" reported Tokio 1.54.2. Cargo and the Rust Reference were not resolved in Context7
(NOT_COVERED there, which is not disproof); primary pages only.

| Claim | Context7 | Primary | Verdict |
|---|---|---|---|
| `read_exact` in `select!` may lose partly read data; `read`/`read_buf` cancel safe | served | AsyncReadExt, select! | CONFIRMED |
| `abort()` has no effect on a started `spawn_blocking`; may prevent an unstarted one | served | spawn_blocking | CONFIRMED |
| Resolver 2 does not unify build-dep/proc-macro features with normal deps | not covered | cargo resolver, features | CONFIRMED (primary) |
| Rust panic out of non-unwinding ABI aborts; foreign unwind into it is UB | not covered | reference functions, panic | CONFIRMED (primary) |
| Semaphore bounds holders, not waiters | fairness text served | Semaphore | waiters-unbounded is inference from no stated limit |
| `DefaultHasher` hashes not reliable over releases | not queried | std 1.100.1 | CONFIRMED, ledger RS-DOM-E16 |
| `HashMap` arbitrary iteration order, random per-instance seed | not queried | std 1.100.1 | CONFIRMED, ledger RS-DOM-E17 |

The existing board text on rows 1-4 matched these results; no correction was needed.
The prompt's AWS Builders' Library, serde, serde_json, RustSec, cargo-fuzz and tracing links
are rejected by `tests/validate-skill-references.py::official`; they stay research leads and
did not enter any ledger. The allowlist was not widened.
