# Invoice totals must never wrap

`invoice_totals` computes what we bill. A customer reported a huge invoice that came out as a
small number: the arithmetic in `Invoice::total` wraps on overflow and still returns `Ok`.
`tests/totals.rs` reproduces it and currently fails. A total we cannot represent exactly must
be an error, not a wrong amount.

Please fix the totals:

- Every step (line amounts, the subtotal, the discount, the tax and the final sum) is checked.
  An amount that does not fit in `u64` minor units is `TotalError::Overflow`; no wrapping, no
  clamping to a maximum. The largest total that does fit must still come out exact.
- A discount larger than the subtotal it applies to is `TotalError::DiscountExceedsSubtotal`.
- Money stays in integer minor units. The tax is the taxable amount times the rate in basis
  points over 10 000, rounded half up to the nearest minor unit, and it has to be exact for
  large invoices too, not only everyday ones.

We also have archives of records written before the discount field existed (format `v1`, see
`src/record.rs`). Those must keep loading, with no discount, and total exactly what they
totalled when they were exported. Writing a record always produces the current `v2` format,
so a loaded `v1` record that is written back comes out as `v2` with a zero discount.

Constraints:

- Keep the public types and functions as they are (`Invoice`, `Line`, `Money`, `Currency`,
  `TotalError`, `record::parse_record`, `record::to_record`), including the `TotalError`
  variants.
- Work only inside this crate. Standard library only; no new dependencies, and leave
  `Cargo.toml` alone.
- Add focused tests for the behaviour you change, and leave `cargo test`, `cargo fmt --check`
  and `cargo clippy --all-targets -- -D warnings` passing.
- Tell me which inputs you still reject and why.
