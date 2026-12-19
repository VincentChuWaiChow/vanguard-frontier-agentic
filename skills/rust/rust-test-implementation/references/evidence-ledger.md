# Evidence ledger — rust-test-implementation

Every material upstream claim in this skill cites one row below as `[RS-TIMP-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test. std and Cargo pages describe the current stable toolchain (std read for Rust
1.100.1); tokio pages were docs.rs `latest` (tokio 1.54.2, `test-util` feature) and loom pages were
loom 0.7.3. Re-check against the project's locked versions. Property-testing crates such as
proptest and their shrinking or seed-persistence behaviour are not on this board's source
allowlist and have no row; where they appear they are labelled design judgment.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-TIMP-E01 | `loom::model` runs the test closure many times, each with a different thread scheduling, so one run has the spawned thread before a load and another after it; loom simulates the OS scheduler and the Rust memory model | <https://docs.rs/loom/latest/loom/> | Crate documentation, introduction (loom 0.7.3) | 2026-12-18 | VERIFIED |
| RS-TIMP-E02 | Loom tests must be fully deterministic apart from loom types; synchronization must use loom's `Atomic*`, `Mutex`, `RwLock`, `Condvar`, `thread::spawn`, `UnsafeCell`; library code selects loom or std types with a `cfg(loom)` flag set through `RUSTFLAGS="--cfg loom"`; loom tests should run with `--release` | <https://docs.rs/loom/latest/loom/> | Writing tests; Running Loom Tests (loom 0.7.3) | 2026-12-18 | VERIFIED |
| RS-TIMP-E03 | Code that does not use loom's replacement types is invisible to loom; exhaustive search is the default and large models can be bounded with `LOOM_MAX_PREEMPTIONS` or `Builder::preemption_bound` (2 or 3 catches most bugs); loom cannot model every reordering allowed by `Relaxed` ordering; interleavings grow exponentially with thread count | <https://docs.rs/loom/latest/loom/> | Limitations and Caveats (loom 0.7.3) | 2026-12-18 | VERIFIED |
| RS-TIMP-E04 | A failing loom execution can be isolated and replayed with `LOOM_CHECKPOINT_FILE` and `LOOM_CHECKPOINT_INTERVAL` (with the `checkpoint` feature), and traced with `LOOM_LOG` and `LOOM_LOCATION` | <https://docs.rs/loom/latest/loom/> | Debugging Loom Failures (loom 0.7.3) | 2026-12-18 | VERIFIED |
| RS-TIMP-E05 | Loom's scheduler is deliberately not fair, so loops that wait for another thread's progress (spin locks) must call `loom::thread::yield_now` | <https://docs.rs/loom/latest/loom/> | Yielding (loom 0.7.3) | 2026-12-18 | VERIFIED |
| RS-TIMP-E06 | `tokio::time::pause` (feature `test-util`) freezes tokio's `Instant::now()`; it needs the `current_thread` runtime (the `#[tokio::test]` default) or `start_paused`; when paused and the runtime has no work, the clock auto-advances to the next pending timer; std's `Instant` is unaffected | <https://docs.rs/tokio/latest/tokio/time/fn.pause.html> | Function pause; Auto-advance (tokio 1.54.2) | 2026-12-18 | VERIFIED |
| RS-TIMP-E07 | `std::sync::Barrier` lets multiple threads synchronize the beginning of some computation | <https://doc.rust-lang.org/std/sync/struct.Barrier.html> | Struct Barrier (Rust 1.100.1) | 2026-12-18 | VERIFIED |
| RS-TIMP-E08 | `cargo test` builds a libtest executable that runs `#[test]` functions in multiple threads; `-- --test-threads=N` sets the thread count | <https://doc.rust-lang.org/cargo/commands/cargo-test.html> | Description; Test options | 2026-12-18 | VERIFIED |
| RS-TIMP-E09 | `JoinHandle::join` returns `Err` with the panic payload if the thread panicked, and thread completion happens-before join returns | <https://doc.rust-lang.org/std/thread/struct.JoinHandle.html> | Method join (Rust 1.100.1) | 2026-12-18 | VERIFIED |
| RS-TIMP-E10 | By default `select!` randomly picks which branch to poll first; `biased;` polls branches in written order, top to bottom | <https://docs.rs/tokio/latest/tokio/macro.select.html> | Fairness (tokio 1.54.2) | 2026-12-18 | VERIFIED |
| RS-TIMP-E11 | std `SyncSender::try_send` returns immediately on a full buffer; `TrySendError::Full(T)` carries the value and `Disconnected(T)` means the receiver is gone | <https://doc.rust-lang.org/std/sync/mpsc/enum.TrySendError.html> | Variants Full, Disconnected (Rust 1.100.1) | 2026-12-18 | VERIFIED |
| RS-TIMP-E12 | tokio `Sender::try_send` returns an error immediately when the buffered count equals the channel capacity or the receive half is closed or dropped | <https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Sender.html> | Method try_send (tokio 1.54.2) | 2026-12-18 | VERIFIED |
| RS-TIMP-E13 | tokio `Receiver::close` stops further sends but lets the receiver drain buffered messages; `recv` must be called until `None` to guarantee no message is dropped | <https://docs.rs/tokio/latest/tokio/sync/mpsc/struct.Receiver.html> | Method close (tokio 1.54.2) | 2026-12-18 | VERIFIED |
| RS-TIMP-E14 | `std::sync::mpsc::Receiver::recv_timeout` returns an error on timeout or hang-up, so a test can bound a wait instead of hanging | <https://doc.rust-lang.org/std/sync/mpsc/struct.Receiver.html> | Method recv_timeout (Rust 1.100.1) | 2026-12-18 | VERIFIED |
