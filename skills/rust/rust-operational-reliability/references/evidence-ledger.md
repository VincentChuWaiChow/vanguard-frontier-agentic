# Evidence ledger — rust-operational-reliability

Every material upstream claim in this skill cites one row below as `[RS-OPS-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Tokio rows were read from `docs.rs/tokio/latest` (floating; the Runtime page
showed 1.54.1 at retrieval). They do not prove the behaviour of an older pinned Tokio.
Re-check against the project's locked version. Serde, orchestrator, and telemetry-platform
documentation is not on the allow-list, so no row covers them and statements about them are
design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-OPS-E01 | A spawned task starts running immediately; dropping its JoinHandle detaches the task, which keeps running with its return value lost | <https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html> | Struct JoinHandle | 2026-12-08 | VERIFIED |
| RS-OPS-E02 | A JoinError reports a task that failed to complete; is_panic is true when the task panicked and into_panic returns the panic payload | <https://docs.rs/tokio/latest/tokio/task/struct.JoinError.html> | Struct JoinError; is_panic; into_panic | 2026-12-08 | VERIFIED |
| RS-OPS-E03 | abort() has no effect on a spawn_blocking task that has already started running | <https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html> | impl JoinHandle, abort | 2026-12-08 | VERIFIED |
| RS-OPS-E04 | Runtime shutdown waits indefinitely for started spawn_blocking tasks; shutdown_timeout stops waiting but does not cancel them | <https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html> | Function spawn_blocking | 2026-12-08 | VERIFIED |
| RS-OPS-E05 | On runtime shutdown, spawned tasks keep running until they yield and are then dropped, blocking functions run until they return, and Drop waits forever for this | <https://docs.rs/tokio/latest/tokio/runtime/struct.Runtime.html> | Shutdown (tokio 1.54.1) | 2026-12-08 | VERIFIED |
| RS-OPS-E06 | The profile panic setting selects unwind or abort, where abort terminates the process; dev and release default to unwind; tests, benchmarks, build scripts, and proc macros ignore the setting | <https://doc.rust-lang.org/cargo/reference/profiles.html> | panic | 2026-12-08 | VERIFIED |
| RS-OPS-E07 | std::process::exit terminates the process without running destructors on the current or any other thread's stack; returning a Termination type from main is preferred | <https://doc.rust-lang.org/std/process/fn.exit.html> | Function exit | 2026-12-08 | VERIFIED |
| RS-OPS-E08 | When the main thread terminates the whole program shuts down even if other threads are running, and destructors on their stacks may not run | <https://doc.rust-lang.org/std/thread/index.html> | The threading model | 2026-12-08 | VERIFIED |
| RS-OPS-E09 | JoinSet abort_all aborts tasks without removing them; call join_next in a loop to wait for cancellation to complete | <https://docs.rs/tokio/latest/tokio/task/join_set/struct.JoinSet.html> | abort_all | 2026-12-08 | VERIFIED |
