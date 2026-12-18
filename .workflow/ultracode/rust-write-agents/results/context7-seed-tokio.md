# Context7 seed: tokio cancellation safety (retrieved 2026-12-18)

Library resolved: `/tokio-rs/tokio` (High reputation; also listed `/websites/rs_tokio`, `/websites/rs_tokio_tokio`).
Requested version: none (no version passed; the project pins none for this task). Served: unversioned
source snapshot (`tokio/src/...` on `master`); Context7 did not state a release number.
docs.rs `latest` served **tokio 1.54.2** (select page and AsyncReadExt page both).

## Query 1: `AsyncReadExt::read_exact` in `select!`
Context7 passage (from `tokio/src/io/util/async_read_ext.rs`): "This method is not cancel safe. If the method
is used as a branch in `tokio::select!` and another branch completes first, then some data may already have
been read into `buf`."
docs.rs (tokio 1.54.2, `AsyncReadExt::read_exact`, section "Cancel safety"): identical text. **Agree.**
Note: docs.rs also says that on error "it is unspecified how many bytes it has read".

## Query 2: `select!` cancellation-safety documentation
Context7 returned only a summary ("discarded futures are dropped; per-branch futures must be
cancellation-safe") plus, on the second query, `JoinSet::join_next` (cancel safe) and
`Semaphore::acquire_owned` (not cancel safe: loses queue place). It did **not** return the section's method lists.
docs.rs (`macro.select.html`, "Cancellation safety"): safe list includes `mpsc::Receiver::recv`,
`UnboundedReceiver::recv`, `TcpListener::accept`; not safe, "can lead to loss of data": `AsyncReadExt::read_exact`,
`read_to_end`, `read_to_string`, `AsyncWriteExt::write_all`; not safe because of fairness queue:
`Mutex::lock`, `RwLock::read/write`, `Semaphore::acquire`, `Notify::notified`. Definition: "If you have a future
that has not yet completed, then it must be a no-op to drop that future and recreate it." Also: cancelling
something not cancel safe "is not necessarily wrong", e.g. at application shutdown.
**Agreement:** the summary agrees; Context7 is a strict subset (the lists and definition come from docs.rs only).
Context7 additionally says "`biased` ... may starve later branches"; docs.rs Fairness says by default a random branch is polled first.
No disagreement found. The guides cite docs.rs rows only; Context7 corroborates.
