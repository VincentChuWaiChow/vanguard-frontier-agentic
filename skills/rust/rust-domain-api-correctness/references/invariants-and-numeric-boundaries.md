# Invariants and numeric boundaries

## 1. Failure this addresses

An order is charged the wrong amount, or reaches a state the business never allows. Examples:
a refund on an order that was never paid, or a negative quantity converted to zero. The code
compiles, and the unit tests pass under the dev profile. In production, a cast truncated, a
float rounded the wrong way, or an overflow wrapped silently under the release profile.
Nothing panicked, and nothing was logged.

Decision supported: **which invariants and numeric rules must hold, what carries each one
(type, constructor, runtime check), and does every reachable input respect it in the profile
that runs in production?**

## 2. Applicability

- Any Rust code that models domain values (money, quantities, units, identifiers) or state
  transitions, or that converts between numeric types.
- Overflow and cast semantics come from the Rust Reference. Profile defaults come from the
  current Cargo book. A project can override any profile setting in its root `Cargo.toml` or
  through Cargo configuration, so read the actual production profile before concluding.
- Whether a test suite *establishes* these invariants is a question for
  `rust-verification-agent`. This reference states what must hold.

## 3. Invariant

| Concern | Must hold |
|---|---|
| Domain values | A value that can be constructed is valid: private fields plus a validating constructor, or an enum whose variants are exactly the legal cases |
| State transitions | Only legal transitions compile or are accepted; each transition carries the data it needs |
| Exact quantities | No binary floating point for money or counts; integer minor units with an explicit scale and currency |
| Conversions | Every narrowing or sign-changing conversion is checked and has a defined error |
| Arithmetic | Every reachable overflow is handled by an explicit `checked_*`, `saturating_*`, or `wrapping_*` choice made for the business rule |

## 4. Decision procedure

1. **List the invariants** in business terms ("an order is refunded only after it is paid").
2. **Find each carrier.** If the type has public fields, any caller can break the invariant.
   Breaking a safe-code invariant is a logic error, not undefined behaviour: the program may
   then panic, give incorrect results, or behave differently between builds [RS-DOM-E13]. The
   compiler will not catch it.
3. **Find every `as` between numeric types.** Integer narrowing truncates [RS-DOM-E04]. Float to
   integer rounds toward zero, maps NaN to 0, and saturates out-of-range values [RS-DOM-E05].
   None of these is an error, so a wrong amount flows on silently.
4. **Find every arithmetic operator on reachable input.** Determine the production profile.
   The dev profile has `overflow-checks = true` and the release profile has
   `overflow-checks = false`. `test` inherits dev and `bench` inherits release [RS-DOM-E03].
   With checks on, integer operators panic on overflow [RS-DOM-E02]. With them off, the
   Reference allows silently wrapped two's-complement results [RS-DOM-E01]. So the test suite
   can panic while production stores a wrapped value. (One exception: signed `MIN / -1` and
   `MIN % -1` are checked even when overflow checks are disabled [RS-DOM-E02].)
5. **Choose the operation from the business rule.** Use `checked_*` when overflow means
   "reject" (`checked_add` returns `None` on overflow [RS-DOM-E06]), `saturating_*` when a cap
   is the defined behaviour, and `wrapping_*` only for values that really are modular, such as
   hashes or sequence counters.
6. **Write boundary examples** for each rule: zero, one, maximum, maximum plus one, negative,
   NaN or malformed text, and the rounding midpoint.

## 5. Defective case

```rust
pub struct Order {
    pub id: u64,
    pub customer_id: u64,
    pub total: f64,          // dollars
    pub state: String,       // "new" | "paid" | "refunded"
}

pub fn to_cents(amount: f64) -> u32 {
    (amount * 100.0) as u32
}

pub fn line_total_cents(unit_price_cents: u32, qty: u32) -> u32 {
    unit_price_cents * qty
}

pub fn refund(o: &mut Order) {
    o.state = "refunded".into();
}
```

Analysis:

- **Float money.** `19.99 * 100.0` evaluates to `1998.9999999999998` in `f64`. `as u32` rounds
  toward zero, so the result is `1998` and one cent is lost [RS-DOM-E05]. A negative amount
  saturates to `0` and NaN becomes `0` [RS-DOM-E05]. Both are silent.
- **Release overflow.** With `unit_price_cents = 4_000_000` and `qty = 2_000`, the true product
  (8,000,000,000) exceeds `u32::MAX`. Under the dev and test profiles this panics. Under the
  default release profile, overflow checks are off [RS-DOM-E03] and the Reference permits a
  wrapped result [RS-DOM-E01]. Wrapping modulo 2^32 gives `3_705_032_704`, a plausible-looking
  wrong total.
- **Stringly state.** Any code can set `state` to any string. `refund` accepts an order that
  was never paid.
- **Id mix-up and public fields.** `id` and `customer_id` share a type, so swapping them
  compiles, and public fields let every caller bypass any future validation (design judgment).
  A value that breaks the invariant is a logic error, not UB, but can produce incorrect
  results [RS-DOM-E13].

## 6. Corrected approach

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct OrderId(u64);
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct CustomerId(u64);

/// Minor units (cents) of one currency. Non-negative by construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cents(u64);

#[derive(Debug)] pub enum MoneyError { Overflow, Negative, Malformed }

impl Cents {
    pub fn times(self, qty: u32) -> Result<Cents, MoneyError> {
        self.0.checked_mul(u64::from(qty)).map(Cents).ok_or(MoneyError::Overflow)
    }
    pub fn plus(self, other: Cents) -> Result<Cents, MoneyError> {
        self.0.checked_add(other.0).map(Cents).ok_or(MoneyError::Overflow)
    }
}

pub enum OrderState {
    New,
    Paid { payment_ref: PaymentRef, amount: Cents },
    Refunded { payment_ref: PaymentRef, refund_ref: RefundRef },
}

impl Order {
    pub fn refund(self, refund_ref: RefundRef) -> Result<Order, (Order, NotPaid)> {
        match self.state {
            OrderState::Paid { payment_ref, .. } => Ok(Order { state: OrderState::Refunded { payment_ref, refund_ref }, ..self }),
            _ => Err((self, NotPaid)),
        }
    }
}
```

- Parse decimal amounts from text directly into minor units with an explicit scale and
  rounding rule. Never route them through `f64`. The parser and the rounding rule are
  **design judgment**; the business owner states the rule.
- Overflow is handled explicitly with `checked_mul` and `checked_add` [RS-DOM-E06], so the
  outcome no longer depends on the profile.
- Why the naive fix is not enough: setting `overflow-checks = true` in the release profile turns
  a wrong amount into a panic. That is better than silent corruption, but a panic is not a
  business answer. The request still fails with no defined error, and a mid-operation panic
  can leave partial state behind. Keep the setting as defence in depth if the owner wants it,
  but the domain code still needs explicit checked operations.

## 7. Validation steps and expected behaviour

Nothing has been run. The owner also runs them under the release profile (`cargo test
--release`), because overflow behaviour differs by profile [RS-DOM-E03].

| Property | Test | Expected |
|---|---|---|
| Amount parsing is exact | `"19.99"` → `Cents(1999)`; `"0.29"` → `Cents(29)` | Exact values; no float involved |
| Malformed amounts are rejected | `"-1"`, `"NaN"`, `"1e400"`, `""`, `"1.999"` (scale 2) | `Negative`, `Malformed`, or a rounding error as defined; never `Cents(0)` |
| Overflow is rejected | `Cents(u64::MAX).times(2)` | `Err(Overflow)` under both dev and release |
| Illegal transition is refused | `refund` on `New` | `Err(NotPaid)`; the state is unchanged |
| Ids cannot be swapped | Pass a `CustomerId` where an `OrderId` is expected | Compile error (checked by a compile-fail test) |
| Property over the range | Property test: `times` agrees with `u128` multiplication whenever the result fits | Holds; route the strength of this evidence to `rust-verification-agent` |

## 8. Valid and ambiguous cases

- **Valid:** `wrapping_add` on a sequence counter whose protocol defines wrap-around. This is
  the business rule, so do not flag it.
- **Valid:** `as` widening from `u32` to `u64`; it cannot truncate (`u64::from` is clearer).
- **Valid:** `f64` for a measured physical quantity, such as a sensor reading, where the
  business tolerates relative error. Exactness is not the invariant there.
- **Ambiguous:** the release profile already sets `overflow-checks = true`. No silent wrap, but
  overflow is still a panic, not a defined error. Severity depends on whether that panic aborts
  a transaction cleanly, which depends on surrounding code; ask for it.
- **Ambiguous:** rounding of currency conversions. Banker's rounding versus half-up is a
  business or regulatory rule. Report it as unknown until the owner states it.

## 9. Recovery implications

- Records already stored with truncated or wrapped amounts are not fixed by deploying the
  correction. The owner needs a reconciliation query, for example recomputing totals from line
  items in exact arithmetic and comparing them, plus a repair plan with sign-off.
- Changing `Order.state` to an enum changes its serialized form; plan it with
  `public-api-and-serialization-compatibility.md`.

## 10. Sources and evidence limits

- Overflow is erroneous; debug-assertion builds must panic, other builds may wrap:
  [RS-DOM-E01]. Operators panic in debug mode, with the `MIN / -1` exception: [RS-DOM-E02].
  Profile defaults for `overflow-checks`: [RS-DOM-E03].
- `as` truncation and float-to-integer rounding, NaN, and saturation: [RS-DOM-E04] [RS-DOM-E05].
  `checked_add` returns `None` on overflow: [RS-DOM-E06]. Logic errors are not UB but are
  unpredictable: [RS-DOM-E13].
- No source here establishes a correct rounding rule for any currency, a decimal-parsing
  library's behaviour, or that a given test suite covers the boundaries. These are business
  rules, unverified library behaviour, or verification questions.
