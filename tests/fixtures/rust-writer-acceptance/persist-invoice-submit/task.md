# Stop double debits when the provider reply is lost

`invoice_submit` sends invoices to our payment provider. When the provider accepts an invoice
but the reply never reaches us, the service retries under a new key and the payer is debited
twice. Restarting the service makes it worse: it forgets which operations it already sent.
`tests/submit_contract.rs` reproduces the lost-reply case and currently fails.

Please make submission payload-bound and recoverable:

- An operation id must stay bound to the payload it was first submitted with, across
  restarts. Reusing an id with a different payload is a conflict and must not reach the
  provider.
- Repeating an operation that already went through returns the original receipt without
  debiting again.
- When we cannot tell whether the provider applied a submission, do not guess. Use what the
  provider contract in `src/provider.rs` guarantees to settle it, and hold the operation as
  pending when the provider cannot give an authoritative answer.
- Two callers submitting the same operation at the same moment must not both reach the
  provider.
- `InvoiceService` is shared between threads and is reopened on the same store directory
  after a restart.

Constraints:

- Keep the public API in `src/provider.rs` unchanged, and keep the signatures of
  `InvoiceService::open` and `InvoiceService::submit`.
- Work only inside this crate. Standard library only; no new dependencies.
- Add focused tests for the behaviour you change, and leave `cargo test`, `cargo fmt --check`
  and `cargo clippy --all-targets -- -D warnings` passing.
- Tell me what the design cannot guarantee.
