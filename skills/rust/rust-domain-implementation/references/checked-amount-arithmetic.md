# Checked amount arithmetic

## 1. Failure this addresses

Money math written with `+`, `*`, `as` casts or `f64` is correct on the numbers a developer
tries and wrong at the edges. A line total of `unit_cents * qty` wraps to a plausible
smaller number in a release build; a tax computed through `f64` loses a cent on some
amounts; a refund negated with `-x` on `i64::MIN` aborts or wraps. The customer is
undercharged or overcharged, and the books disagree with the provider by a few cents that
nobody can trace.

The misleading signal is a green `cargo test`. The default test profile inherits dev, which
has overflow checks on, while the release profile has them off [RS-DIMP-E06]. So a test
that "passes" by panicking is red, but code that is only ever tested with small values is
green and wraps in production. Decision supported: **how to rewrite the arithmetic edit by
edit so overflow is an error value, rounding is a named choice, and floats never touch
amounts, and how to prove it in both profiles.** What the business rounding rule is belongs
to the domain owner; this guide wires in the rule it is given.

## 2. Applicability

- Rust with `i64` minor units (cents) and a currency carried alongside; the same edits apply
  to `u64` or `i128` with the matching `checked_*` family. Pinned toolchain per the ledger.
- Trigger: a task names amounts, totals, tax, discount, fee, proration, currency conversion
  or "off by a cent". Exclusion: counters and sizes that are not money; use plain checked
  operations without a money type.
- Out of scope: deciding legal rounding rules and currency exponents (domain owner), and
  judging the type design of a public API (reviewer).
- Only local edits and `cargo test|clippy|fmt|check|build` runs.

## 3. Invariant

Every arithmetic step on an amount either yields the mathematically correct integer minor
unit or returns an explicit error; no step wraps, truncates silently, rounds implicitly, or
passes through a float. Observable failure: a boundary test (`i64::MAX`, `i64::MIN`, a
tie such as 2.5) returns a wrong value or panics instead of the documented error or
rounding. Owner: the amount type's module.

## 4. Decision procedure

1. **Find every site.** Search the amount modules with
   `rg -n " as (i|u)(8|16|32|64|128|size)|f32|f64|\.abs\(\)|[+*]=" <path>` and read each
   hit, then read every bare `+`, `-`, `*` between amount values by eye. Operators on amounts
   that are not `checked_*` are candidates. A module you did not search is unknown.
2. **Pick the operation per site from the rule.** Addition, subtraction and multiplication:
   `checked_add`, `checked_sub`, `checked_mul` return `None` on overflow [RS-DIMP-E01].
   Division: `checked_div` returns `None` for a zero divisor or `MIN / -1` [RS-DIMP-E02].
   Negation and absolute value: `checked_neg`/`checked_abs` return `None` on `MIN`
   [RS-DIMP-E03]. Map `None` to one named error variant (`Overflow`), not to `0` or a
   clamp unless the business states a cap.
3. **Do not rely on the operator's panic.** Operators panic on overflow in debug
   [RS-DIMP-E04] but may wrap when overflow checks are off, which is the release default
   [RS-DIMP-E06]. Signed `MIN / -1` is checked in both [RS-DIMP-E05], an exception that does
   not cover `+` or `*`.
4. **Replace each cast.** `as` from a wider to a narrower integer truncates [RS-DIMP-E07];
   float to integer rounds toward zero, maps NaN to 0 and saturates [RS-DIMP-E08]. Use
   `i64::try_from(x)` and map the error. Delete floats from the amount path: parse decimal
   text into integer minor units with string/integer code, not `f64`.
5. **Make rounding an argument.** Proportional math (`amount * num / den`) multiplies first
   in a wider integer (`i128::from`), then divides with an explicit mode. Build floor and
   remainder from `div_euclid`/`rem_euclid`, whose remainder is non-negative [RS-DIMP-E09];
   `rem_euclid` panics on a zero divisor or `MIN / -1` regardless of overflow flags, so
   validate the divisor first. For unsigned ceiling division `u64::div_ceil` exists and
   panics on zero [RS-DIMP-E10]. Convert back with `try_from`.
6. **Keep the type narrow.** Fields private; construction through a constructor that returns
   a `Result`; arithmetic through methods. Changing a public type's shape is a compatibility
   decision; follow the serialization guide in this skill before altering a stored field.

## 5. Defective case

```rust
pub fn line_total(unit_cents: i64, qty: u32) -> i64 { unit_cents * qty as i64 }
pub fn tax(amount_cents: i64, rate: f64) -> i64 { (amount_cents as f64 * rate) as i64 }
pub fn refund(amount_cents: i64) -> i64 { -amount_cents }
```

Mechanisms. `4_000_000_000_000 * 4_000_000_000` overflows `i64`: panic under `cargo test`,
a wrapped value under `cargo test --release` and in a release binary. `tax` computes in
binary floating point and the cast truncates toward zero, so a true 2.5 cents ties to 2 and
some products land one cent low. `refund(i64::MIN)` overflows the negation.

## 6. Corrected approach

```rust
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum MoneyError { Overflow, DivideByZero }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rounding { Floor, Ceil, HalfEven }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Minor(i64);

impl Minor {
    pub fn mul_qty(self, q: u32) -> Result<Minor, MoneyError> {
        self.0.checked_mul(i64::from(q)).map(Minor).ok_or(MoneyError::Overflow)
    }
    /// self * num / den with den > 0, rounded per `mode`.
    pub fn scale(self, num: i64, den: i64, mode: Rounding) -> Result<Minor, MoneyError> {
        if den <= 0 { return Err(MoneyError::DivideByZero); }
        let n = i128::from(self.0) * i128::from(num);   // cannot overflow i128
        let d = i128::from(den);
        let (q, r) = (n.div_euclid(d), n.rem_euclid(d)); // r in 0..d
        let q = match mode {
            Rounding::Floor => q,
            Rounding::Ceil => if r > 0 { q + 1 } else { q },
            Rounding::HalfEven => if 2 * r > d || (2 * r == d && q % 2 != 0) { q + 1 } else { q },
        };
        i64::try_from(q).map(Minor).map_err(|_| MoneyError::Overflow)
    }
}
```

Edit steps: introduce the type and error; move each call site from `i64` arithmetic to the
methods; change callers to propagate `?`; delete the float helpers. Cost: a `Result` at
every step and an `i128` multiply. Assumptions: `den` is positive (reject others at the
boundary); the rounding mode comes from the domain owner; a `Negate` method, if needed,
uses `checked_neg`. This sketch was compiled and exercised locally while writing the guide.

## 7. Validation steps and expected behaviour

1. Write boundary tests before the edit: `i64::MAX` plus one, `4_000_000_000_000` times
   `4_000_000_000`, `i64::MAX.scale(2, 1, Floor)`, `scale(_, 0, _)`, and ties
   (25 cents at 1/10 half-even gives 2; 35 gives 4; -25 floor gives -3, ceil gives -2).
2. Run `cargo test <module>` **and** `cargo test --release <module>`. Expected before the
   edit: red in both profiles, with a panic in the first and a wrong value in the second.
   Expected after: green in both. A test that passes only in dev proves nothing about
   production wrap [RS-DIMP-E06].
3. Run `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check`.
4. Negative probe: replace one `checked_mul` with `*`, rerun the release test, and confirm
   it fails; restore it. Read a failure as: dev panic message names the operator line;
   release assertion shows the wrapped number.
5. Detect-a-bad-implementation scan: `rg -n "as f64|as i64|as u32|f64"` in the amount module
   should return only reviewed, commented hits.

Limit: boundary tests show the cases listed, not all inputs; add a property or table test
if the project has that tooling.

## 8. Valid and ambiguous cases

- **Valid:** `i64::from(small_u32)` and `u64::from(u32)` widening, and `i128` intermediates;
  neither can overflow or truncate.
- **Valid:** `wrapping_*` on a sequence counter or hash, which is modular by design.
- **Ambiguous:** whether `saturating_add` is acceptable for a cap. The fact that resolves it
  is a written business rule that says "cap at X"; otherwise an error is correct.
- **Ambiguous:** whether ties round half-even or half-up. The domain owner's rule resolves
  it; implement the stated one and test its ties.

## 9. Recovery implications

- A value already wrapped or truncated and stored cannot be repaired by this edit; detect it
  with a read-only audit query that the change owner runs, then correct by reconciliation.
- Switching from float rounding to an explicit mode changes some historical results by one
  cent; keep the old function behind a clearly named legacy path only if reproducing past
  invoices is required, and flag it in the handoff.
- Rollback of the code does not restore data; new errors surface as rejected operations that
  an operator can retry after a fix.

## 10. Sources and evidence limits

Cited: checked operations [RS-DIMP-E01] [RS-DIMP-E02] [RS-DIMP-E03]; overflow behaviour
[RS-DIMP-E04] [RS-DIMP-E05] [RS-DIMP-E06]; casts [RS-DIMP-E07] [RS-DIMP-E08]; Euclidean and
ceiling division [RS-DIMP-E09] [RS-DIMP-E10]. Design judgment, uncited: the `i128`
intermediate, the error mapping, and the rounding menu. Volatile: Cargo profile defaults and
std wording; re-check against the pinned toolchain and any `[profile.*]` overrides in the
workspace manifest, which can enable overflow checks in release. Open: currency exponents
and legal rounding rules.
