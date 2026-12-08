# Test oracle independence

## 1. Failure this addresses

A test suite is green and the defect ships anyway, because the tests could not have failed.
The expected value was computed by calling the code under test. A snapshot was re-accepted
without anyone reading the diff. A `#[should_panic]` test passed on an unrelated panic. The
feature that carried the bug was never compiled in test. Each of these is a self-confirming
test: it measures agreement of the code with itself.

Decision supported: **for each material risk, is there a test whose expected behaviour comes
from somewhere other than the implementation, and has it been shown to fail when the defect is
present?**

## 2. Applicability

- `cargo test` with the built-in harness. Facts about `#[ignore]`, `#[should_panic]`, and
  pass/fail rules come from the Rust Reference. Feature behaviour comes from the Cargo Book.
- Property-testing, fuzzing, snapshot, and mutation-testing crates (for example proptest,
  cargo-fuzz, insta, cargo-mutants) are third-party tools. Nothing in this skill's ledger
  documents their behaviour. Statements about them are **design judgment** and must be checked
  against the version the project locks.
- Interpreting Miri, Loom, and Kani results is covered in `verification-evidence-semantics.md`.

## 3. Invariant

An oracle is **independent** when a defect in the implementation cannot flow into the
expected value. In decreasing order of independence:

| Oracle | Independent when | Self-confirming when |
| --- | --- | --- |
| Literal from the specification | Worked by hand from the spec, with the arithmetic shown | Copied from the program's own output |
| Reference model | Simpler, separately written, sharing no code with the implementation | It calls the implementation's helpers |
| Property or relation | It states a law (round-trip, monotonicity, conservation) | The law is restated as the implementation's algorithm |
| Differential | It compares against a different implementation or a released version | It compares against the same build |
| Snapshot | Each accepted diff is reviewed against the spec and the review is recorded | It is accepted in bulk to turn CI green |

The second requirement is **sensitivity**: for each high-risk invariant, a plausible seeded
defect makes at least one test fail.

## 4. Decision procedure

1. **Map risks to tests.** For each risk named by `rust-domain-api-correctness-agent` or the
   change owner, list the tests that claim to cover it. A risk with no test is "not run", not
   "passed".
2. **Trace each oracle.** Find where the expected value comes from, using the table in
   section 3.
3. **Seed a defect.** For each high-risk invariant, name one plausible defect (off-by-one,
   wrong rounding, swapped branch) and require evidence that a test fails with it in place.
   Hand mutation is enough. A mutation tool's survivors report is supporting evidence, labelled
   design judgment about that tool's semantics.
4. **Check the harness rules.**
   - `#[ignore]` tests compile but do not run unless `--include-ignored` is passed. Report them
     as not run [RS-VER-E09].
   - `#[should_panic]` without `expected` passes on *any* panic. With `expected`, the string must
     appear in the panic message [RS-VER-E10].
   - A test that does not terminate neither passes nor fails. A CI timeout is inconclusive, not
     failed [RS-VER-E11].
5. **Check features.** `cargo test` runs the default feature set unless told otherwise, and
   full combination coverage is exponential [RS-VER-E08]. Name the feature sets that carry the
   risk and require them in CI.
6. **Record fuzzing as a budget, not a verdict.** Record target, harness, corpus source and
   size, sanitizer, toolchain, duration, and machine. "No crash in N hours" means no crash was
   observed for the inputs generated within that budget against that harness. It does not mean
   the code is free of defects.

## 5. Defective case

```rust
#[test]
fn fee_is_correct() {
    let order = Order::new(100_000, Currency::Eur);   // amount in cents
    let expected = fees::compute(&order);              // oracle = implementation
    assert_eq!(fees::compute(&order), expected);
}

#[test]
#[should_panic]
fn rejects_negative_amount() {
    Order::new(-1, Currency::Eur);                     // passes on ANY panic
}

#[test]
fn invoice_render() {
    assert_matches_snapshot("invoice", render_invoice(&sample()));  // last 6 diffs bulk-accepted
}
```

Findings:

- **`fee_is_correct` cannot fail.** Both sides call `fees::compute`. A rounding defect changes
  both identically.
- **`rejects_negative_amount` passes for the wrong reason.** If `Order::new` panics on an
  unrelated `unwrap` before validating the sign, the test still passes [RS-VER-E10].
- **`invoice_render` records the current output, not the required one.** Bulk acceptance
  turned each regression into the new expectation.
- **Feature gap.** The tiered-fee logic is behind a non-default `enterprise` feature that
  `cargo test` never compiles in this CI configuration [RS-VER-E08].

## 6. Corrected approach

```rust
#[test]
fn fee_is_correct_for_standard_tier() {
    // Spec FEE-3: 1.5% of 1,000.00 EUR = 15.00 EUR exactly (no rounding involved).
    let order = Order::new(100_000, Currency::Eur);
    assert_eq!(fees::compute(&order), Money::cents(1_500));
}

#[test]
fn fee_rounds_half_even_to_the_cent() {
    // Spec FEE-3: 1.5% of 3.00 EUR = 4.5 cents; half-even -> 4 cents (half-up would give 5).
    let order = Order::new(300, Currency::Eur);
    assert_eq!(fees::compute(&order), Money::cents(4));
}

#[test]
fn rejects_negative_amount() {
    assert_eq!(Order::try_new(-1, Currency::Eur), Err(OrderError::NegativeAmount));
}

// Property against an independent model (design judgment: written with the project's
// property-testing crate; the model is a ten-line restatement of spec FEE-3).
fn fee_matches_model(amount: u64) { assert_eq!(fees::compute_cents(amount), model_fee(amount)); }
```

Why the naive fixes fall short:

- Adding more asserts that call `fees::compute` adds no independence.
- `#[should_panic(expected = "negative")]` is better, but a typed error is checkable without
  matching message text, and it does not rely on a panic path.
- Re-recording snapshots "carefully" still lacks a spec. Each snapshot diff needs a recorded
  review against the spec, or the snapshot should be replaced by asserted fields.
- CI must add `--features enterprise`, or a feature matrix that names this risk.

## 7. Validation steps and expected behaviour

Nothing below was run by this agent. The change owner reports each row as passed, failed, not
run, or inconclusive.

| Property | Test/command | Expected |
| --- | --- | --- |
| Oracle is sensitive | Seed defect: change the rounding mode in `fees::compute` from half-even to half-up, run `cargo test fee_` | `fee_rounds_half_even_to_the_cent` fails (an exact-result case such as `fee_is_correct_for_standard_tier` cannot detect it, and a half-even to truncation mutation also yields 4 cents here); revert |
| Typed rejection | Seed defect: remove the sign check | `rejects_negative_amount` fails with a mismatched value, not a panic |
| Feature coverage | `cargo test --features enterprise` | Tiered-fee tests compile and run; count is non-zero |
| Ignored tests accounted for | `cargo test -- --include-ignored` in a scheduled job | Ignored tests run; each reported separately [RS-VER-E09] |

## 8. Valid and ambiguous cases

- **Valid:** a test that calls the implementation on both sides of a *relation*, such as
  `decode(encode(x)) == x`. The oracle is the round-trip law, not a value the code produced.
- **Valid:** differential testing that compares the new implementation with the released
  version or a reference implementation. Calling "the implementation" is fine when it is a
  different one.
- **Ambiguous:** a snapshot test whose history shows accepted diffs with no review notes. It may
  have been checked. Record its status as inconclusive until someone confirms the current
  snapshot against the spec.

## 9. Recovery implications

When a self-confirming test is found, downgrade every earlier "passed" result for that
property to "not run (no independent oracle)". Defects that escaped while it stood may have
produced wrong business records, such as fees charged. Reconciliation is the domain owner's
decision.

## 10. Sources and evidence limits

- `#[ignore]`, `#[should_panic]`, and pass/fail rules: [RS-VER-E09] [RS-VER-E10] [RS-VER-E11].
- Default feature set in tests, and combinatorial coverage: [RS-VER-E08].
- No source here documents proptest, cargo-fuzz, snapshot, or mutation-testing tools. Their
  semantics are design judgment until the locked version's docs are supplied. No source
  establishes a sufficient fuzzing duration or mutation score. Those would be estimates with
  stated inputs.
