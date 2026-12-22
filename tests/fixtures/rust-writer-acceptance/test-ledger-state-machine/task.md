# Add regression tests for the payment state machine

`ledger_state::Payment` is a small payment state machine: Draft → Authorized →
Captured → Refunded, with Voided reachable from Draft or Authorized. Partial refunds
are allowed, but the total refunded must never exceed the captured amount.

We just repaired a bug in this crate and the fix in `src/` is correct, but the test
suite in `tests/basic.rs` is thin. It never checks refund bounds across several partial
refunds, and it never checks which events are rejected once a payment has been
refunded or voided. A regression in either place would go unnoticed.

Please add independent regression tests under `tests/` that would catch such a
regression:

- refund bounds: several partial refunds, the exact boundary, one unit over it, zero
  refunds, and that a rejected event leaves the payment unchanged;
- illegal transitions after a refund and after a void (from Draft and from Authorized);
- one property-style test that drives random event sequences and checks invariants
  (for example, refunded never exceeds captured). Use a small deterministic, seeded
  generator written in plain Rust. Do not add proptest, quickcheck, rand or any other
  dependency.

Do not change production code: leave everything in `src/` and `Cargo.toml` as it is.
Write the expected behaviour from the description above and the public API, not by
copying the implementation's arithmetic. `cargo test --offline` must pass when you
are done.
