# Serialization compatibility

## 1. Failure this addresses

A type or API is "cleaned up" (an amount widens from `u32` to `u64`, a decimal string
becomes integer minor units, a field is renamed) and the new code compiles and passes its
tests. Stored records, queued messages and the previous release still carry the old shape.
The new reader misparses old bytes into a wrong number, rejects them, or the old reader
rejects what the new writer emits. Money in flight is lost or mis-stated during a deploy.

The misleading signal is round-trip tests: encode with the new code, decode with the new
code. They pass for any consistent change and prove nothing about bytes written yesterday.
Decision supported: **how to make the edit so every previously written form still decodes,
with frozen fixtures that fail on a bad change.** The rollout-order and version-number
judgment belongs to the compatibility reviewer; this guide covers the edit and proof.

## 2. Applicability

- Rust, std byte APIs, Rust 1.100-era toolchain per the ledger. Library-specific behaviour
  (serde attributes, a binary format crate) is not on this ledger: design judgment, checked
  against the locked version's documentation.
- Trigger: a task changes a persisted or transmitted type, an integer width, a text format,
  a field name or an enum. Exclusion: a type that never leaves the process.
- Local edits and `cargo test|clippy|fmt|check|build` only; no migration against live data.

## 3. Invariant

For every format version the project has ever written and still retains, the current reader
returns the value that was written, or a typed error; and the writer emits a form that every
reader still running can decode. Observable failure: a frozen old-format fixture decodes to
a different value or errors after the change. Owner: the module that owns the codec.

## 4. Decision procedure

1. **Freeze evidence first.** Before editing, capture the current encoding of three values
   as constants in the test file: a typical value, the minimum, and the maximum. Bytes or
   text, copied from the **old** encoder's output now, never regenerated afterwards.
2. **Find explicit widths and order.** Encode integers with fixed width and
   `to_le_bytes`/`from_le_bytes` [RS-DIMP-E11]. Native-endian conversion varies by platform
   and portable code should avoid it [RS-DIMP-E12]. If the old code used a native-order or
   a hand-rolled layout, the frozen bytes define the truth; match them.
3. **Add a version tag instead of changing meaning.** New layouts get a new tag; old tags
   keep their decoder unchanged. A change without a tag cannot be distinguished from
   corruption. If records already exist without a tag, treat the untagged form as the
   first version and test it.
4. **Widen on read, narrow only with a check.** Reading a `u32` field into `u64` is
   lossless via `u64::from`. Writing in the old narrow form uses `u32::try_from` and an
   error, never `as`, which truncates [RS-DIMP-E07].
5. **Convert units without floats.** Legacy text amounts (`"12.34"`) are parsed with integer
   code (split on the decimal point, check digit count, `checked_mul`/`checked_add`
   [RS-DIMP-E01]); a float parse followed by `as i64` rounds toward zero and can lose a
   cent [RS-DIMP-E08].
6. **Unknown input is a typed error.** An unknown version, short buffer or bad digit returns
   an error variant; the caller decides to hold the record. Never default it to zero.
7. **Keep the writer on the old form until told otherwise.** Gate new-form emission behind
   a constant or config the task names; the default stays old until every reader is known
   upgraded. Which readers exist is evidence from the change owner; absent, assume old ones.

## 5. Defective case

```rust
// before: 4-byte amount, no tag      // after: 8-byte amount, no tag
pub fn encode(a: u64) -> Vec<u8> { a.to_ne_bytes().to_vec() }
pub fn decode(b: &[u8]) -> u64 { u64::from_ne_bytes(b[..8].try_into().unwrap()) }
```

Mechanisms. Old four-byte records make `b[..8]` panic or read unrelated neighbouring bytes
when records are packed. The writer emits eight bytes with no tag, so an old reader reads
the low four and silently drops the high half for large amounts. `to_ne_bytes` makes the
byte order depend on the machine [RS-DIMP-E12], so a record written on one architecture
reads differently on another.

## 6. Corrected approach

```rust
#[derive(Debug, PartialEq)] pub enum DecodeError { Short, UnknownVersion(u8), BadLength(usize) }
/// legacy: [u32, 4 bytes, no tag]  v2: [2][u64 LE], 9 bytes. Records are length-delimited.
pub fn encode_legacy(amount: u64) -> Option<Vec<u8>> {
    let a = u32::try_from(amount).ok()?;                  // no truncation
    Some(a.to_le_bytes().to_vec())                        // byte order from the frozen fixtures
}
pub fn encode_v2(amount: u64) -> Vec<u8> {
    let mut b = vec![2]; b.extend_from_slice(&amount.to_le_bytes()); b
}
pub fn decode(b: &[u8]) -> Result<u64, DecodeError> {
    match (b.len(), b.first().copied()) {
        (4, _) => Ok(u64::from(u32::from_le_bytes(b.try_into().unwrap()))), // legacy, untagged
        (9, Some(2)) => Ok(u64::from_le_bytes(b[1..].try_into().unwrap())),
        (9, Some(v)) => Err(DecodeError::UnknownVersion(v)),
        (0..=3, _) => Err(DecodeError::Short),
        (n, _) => Err(DecodeError::BadLength(n)),
    }
}
```

The untagged four-byte form is the first version (step 3): it keeps its exact bytes and its
decoder, and the record length, not a tag, tells it apart from v2. The `unwrap`s are safe
because each arm fixes the slice length. Edit steps: (1) ship the reader first, with
`decode` accepting both forms; (2) keep the writer on `encode_legacy`, which refuses an
amount above `u32::MAX` instead of truncating it (step 4); (3) switch the writer to
`encode_v2` only behind the flag the task names, once every running reader decodes v2
(step 7). Emitting a tagged form before then breaks every reader still on the old code.
Assumptions to confirm, not guess: records are length-delimited (if they are packed back to
back, a length cannot select the form, so stop and report); and the old writer's
`to_ne_bytes` ran on little-endian hosts, which the frozen fixtures show (if they show
big-endian bytes, decode the legacy form with `from_be_bytes`) [RS-DIMP-E12]. Cost: eight
extra bytes per v2 record and a branch. This sketch was compiled and its tests run locally
(`rustc --test`, 2026-12-18).

## 7. Validation steps and expected behaviour

1. Add the frozen fixtures from step 1 and tests:
   `decode(old fixture)` equals the old value; `encode_legacy` of that value equals the
   fixture exactly; `encode_legacy(u64::from(u32::MAX) + 1)` is `None`; v2 round-trips
   `u64::MAX`; a nine-byte record with tag 9 is `UnknownVersion(9)`; `decode(&[2, 1])` is
   `Short`; a five-byte record is `BadLength(5)`.
2. Run `cargo test <module>` against the **unmodified** codec first if a fixture helper
   exists; the new tests that name the new form fail to compile or fail by assertion.
   After the edit, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
   `cargo fmt --check` are green.
3. Negative probe: change a fixture byte, or switch `to_le_bytes` to `to_be_bytes` in
   `encode_legacy`; the byte-exact test must fail. Restore. A second probe: make the writer
   call `encode_v2` by default; a test that an old-form reader still decodes the writer's
   output must fail.
4. Read a failure: a mismatch on `encode_legacy(...) == fixture` means the writer drifted from
   the old form; a mismatch on `decode(fixture)` means old data would be misread.

Limits: fixtures cover shapes you froze. Stored data in shapes nobody recorded is unknown;
ask the change owner for a read-only sample.

## 8. Valid and ambiguous cases

- **Valid:** adding an optional trailing field behind a new tag while old tags are untouched.
- **Valid:** widening in memory (`u64::from(u32)`) with no change to the stored bytes.
- **Ambiguous:** whether an untagged legacy record exists. The fact that resolves it is a
  sample of stored data or the old encoder's source at the deployed commit.
- **Ambiguous:** whether the old release can be rolled back to. The change owner's
  rollback plan resolves it; until stated, keep the writer on the old form.

## 9. Recovery implications

- Containment: the writer flag stays off; no new-form record exists to strand.
- If new-form records were already written and a reader cannot decode them, roll that reader
  forward; do not rewrite the stored data from here.
- Forward repair of misread values (wrong amounts already derived) is a reconciliation with
  the source system, run by the change owner. The edit cannot repair what was already lost.
- Revert of this diff is safe for data only while no v2 record exists.

## 10. Sources and evidence limits

Cited: little-endian codecs [RS-DIMP-E11]; native-endian caveat [RS-DIMP-E12]; truncating
casts [RS-DIMP-E07]; float-to-integer casts [RS-DIMP-E08]; checked integer operations
[RS-DIMP-E01]. Design judgment, uncited: version tags, frozen fixtures, and holding unknown
input. Volatile: std page wording per toolchain. Open: serialization-library behaviour and
which stored shapes exist in production.
