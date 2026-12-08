# Evidence ledger — rust-async-concurrency

Every material upstream claim in this skill cites one row below as `[RS-ASY-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. Tokio rows were read from `docs.rs/tokio/latest` (floating). They do not
prove the behaviour of an older pinned Tokio. Re-check against the project's locked version.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-ASY-E01 | A spawned task starts running immediately; dropping its JoinHandle detaches the task, which keeps running with its return value lost; awaiting a &mut JoinHandle is cancel safe | <https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html> | Struct JoinHandle; Cancel safety | 2026-12-08 | VERIFIED |
| RS-ASY-E02 | abort() may still observe normal completion if the task had finished; it has no effect on a spawn_blocking task that has started running | <https://docs.rs/tokio/latest/tokio/task/struct.JoinHandle.html> | impl JoinHandle, abort | 2026-12-08 | VERIFIED |
| RS-ASY-E03 | Runtime shutdown waits indefinitely for started spawn_blocking tasks; shutdown_timeout stops waiting but does not cancel them | <https://docs.rs/tokio/latest/tokio/task/fn.spawn_blocking.html> | Function spawn_blocking | 2026-12-08 | VERIFIED |
| RS-ASY-E04 | When the timeout elapses an error is returned and the wrapped future is cancelled by being dropped | <https://docs.rs/tokio/latest/tokio/time/fn.timeout.html> | Function timeout; Cancellation | 2026-12-08 | VERIFIED |
| RS-ASY-E05 | The wrapped future is polled before the deadline is checked, so a future that does not yield can complete past the timeout without an error | <https://docs.rs/tokio/latest/tokio/time/fn.timeout.html> | Function timeout | 2026-12-08 | VERIFIED |
| RS-ASY-E06 | An unbounded mpsc send always succeeds while the receiver is open, buffers arbitrarily, and can run the process out of memory, aborting it | <https://docs.rs/tokio/latest/tokio/sync/mpsc/fn.unbounded_channel.html> | Function unbounded_channel | 2026-12-08 | VERIFIED |
| RS-ASY-E07 | Semaphore acquire_owned distributes permits through a fair queue; cancelling a pending acquire loses the place in the queue | <https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html> | acquire_owned; Cancel safety | 2026-12-08 | VERIFIED |
| RS-ASY-E08 | JoinSet abort_all aborts tasks without removing them; call join_next in a loop to wait for cancellation to complete | <https://docs.rs/tokio/latest/tokio/task/join_set/struct.JoinSet.html> | abort_all | 2026-12-08 | VERIFIED |
| RS-ASY-E09 | Loom permutes executions under the C11 memory model, sees only code using its types, cannot model all relaxed-ordering interleavings, and is boundable by preemptions | <https://docs.rs/loom/latest/loom/> | Limitations and Caveats (loom 0.7.3) | 2026-12-08 | VERIFIED |
| RS-ASY-E10 | Safe Rust prevents data races but not general race conditions; deadlock or nonsensical results from incorrect synchronization are considered safe | <https://doc.rust-lang.org/nomicon/races.html> | Data Races and Race Conditions | 2026-12-08 | VERIFIED |
| RS-ASY-E11 | AsyncWriteExt write_all and AsyncReadExt read_exact are not cancel safe; a losing select branch may leave a partial write or lose data, and a later write_all restarts from the buffer start | <https://docs.rs/tokio/latest/tokio/macro.select.html> | Cancellation safety | 2026-12-08 | VERIFIED |
