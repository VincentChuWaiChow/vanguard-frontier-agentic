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
#[derive(Debug, PartialEq)] pub enum DecodeError { Short, UnknownVersion(u8) }
/// v1: [1][u32 LE]   v2: [2][u64 LE]
pub fn encode_v1(amount: u64) -> Option<Vec<u8>> {
    let a = u32::try_from(amount).ok()?;                  // no truncation
    let mut b = vec![1]; b.extend_from_slice(&a.to_le_bytes()); Some(b)
}
pub fn encode_v2(amount: u64) -> Vec<u8> {
    let mut b = vec![2]; b.extend_from_slice(&amount.to_le_bytes()); b
}
pub fn decode(b: &[u8]) -> Result<u64, DecodeError> {
    match b.first().copied() {
        Some(1) => Ok(u64::from(u32::from_le_bytes(b.get(1..5).ok_or(DecodeError::Short)?.try_into().unwrap()))),
        Some(2) => Ok(u64::from_le_bytes(b.get(1..9).ok_or(DecodeError::Short)?.try_into().unwrap())),
        Some(v) => Err(DecodeError::UnknownVersion(v)),
        None => Err(DecodeError::Short),
    }
}
```

The `unwrap` after `get(1..5)` is safe because the slice length is fixed by the range; keep
it only there. Edit steps: add the tag byte, keep v1 decoding byte-for-byte, add v2, make the
writer call `encode_v1` (falling back to an error, not v2, if the amount does not fit,
unless the task enables v2). Cost: one byte per record and a branch. Assumption: the tag
value space is not already used by an existing format; the frozen fixtures show whether it
is. This sketch was compiled and tested locally while writing the guide.

## 7. Validation steps and expected behaviour

1. Add the frozen fixtures from step 1 and tests:
   decode(old fixture) equals the old value; `encode_v1` of that value equals the fixture
   exactly; `encode_v1(u64::MAX)` is `None`; v2 round-trips `u64::MAX`; `decode(&[9])`
   is `UnknownVersion(9)`; `decode(&[2, 1])` is `Short`.
2. Run `cargo test <module>` against the **unmodified** codec first if a fixture helper
   exists; the new tests that name the new tag fail to compile or fail by assertion.
   After the edit, `cargo test`, `cargo clippy --all-targets -- -D warnings` and
   `cargo fmt --check` are green.
3. Negative probe: change a fixture byte, or switch `to_le_bytes` to `to_ne_bytes` and
   test a big-endian expectation; the byte-exact test must fail. Restore.
4. Read a failure: a mismatch on `encode_v1(...) == fixture` means the writer drifted from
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
