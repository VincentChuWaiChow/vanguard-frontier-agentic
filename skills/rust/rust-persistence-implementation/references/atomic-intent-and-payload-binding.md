# Atomic intent and payload binding

## 1. Failure this addresses

A submit path calls the provider first and records the operation afterwards, or records it
with a non-exclusive write. A crash between the two leaves a provider-side debit with no
local trace. The restart sees nothing, mints a fresh key and charges again. In the other
variant the record is keyed only by the idempotency key, so a retry with a changed amount
finds the first attempt's record and is answered as if the new amount had run. The customer
pays twice or is told a different amount was charged; finance pays for reconciliation.

The misleading signal is a unit test that submits twice in one process against an in-memory
map. It passes because the map is never lost and the payload never changes between calls.
Decision supported: **which edit makes the intent record exist, durably and bound to the
payload, before the external call, and how the edit is proven.** Whether "same intent" means
what the business says is a design judgment owned by the domain reviewer; this guide
implements the answer it is given.

## 2. Applicability

- Rust 1.100 era std; the `std::fs` calls below are cited for the toolchain read on the
  ledger date. Re-check against the pinned toolchain. Unix and Windows both apply; rename
  semantics differ at the edges [RS-PIMP-E04].
- Local file-backed records. For a database table the same shape holds (insert-if-absent,
  then commit before the call), but SQL semantics are outside this ledger: design judgment,
  checked against the engine's own documentation.
- Trigger: a task names an idempotency key, operation record, outbox, retry, or "restart
  forgets work". Exclusion: a call that is harmless to repeat; say why in the handoff.
- Never run against a live store or provider. Tests use a temporary directory and a fake
  provider that keeps its own effect log.

## 3. Invariant

For each authorized operation there is exactly one durable record, created before the first
external call, and it carries a fingerprint of the payload fields that define the effect.
Observable failure: killing the process after the provider accepts leaves no record, or a
changed payload under an existing key is answered as a replay. Owner: the persistence
module (this writer). The business rule for a changed payload belongs to the domain owner.

## 4. Decision procedure

1. **Locate the call site.** Find where the provider is invoked and what precedes it. List
   every statement that writes state before the call. Stop condition: the key is minted
   inside the retry loop. That is a defect in identity, not storage; fix it by moving key
   creation to the operation's first creation and report the move.
2. **Choose the exclusive primitive.** For a file record use `OpenOptions::new().write(true)
   .create_new(true)`: it is atomic and fails with `AlreadyExists` if anything exists at the
   path [RS-PIMP-E01] [RS-PIMP-E02]. A prior `exists()` check is the race it exists to avoid.
3. **Name the fingerprint input.** List the payload fields that change the effect (amount,
   currency, payee). Exclude trace ids and timestamps. Encode each field with a length
   prefix and fixed-endian integers (`u64::to_le_bytes` [RS-PIMP-E08]); never `to_ne_bytes`,
   which varies by platform [RS-PIMP-E09].
4. **Choose the digest.** `std::hash::DefaultHasher` is not specified and its hashes must not
   be relied on over releases [RS-PIMP-E07]; a record written by one toolchain would read as a
   conflict after an upgrade. Use the digest the project already depends on (design
   judgment); if none exists, stop and ask rather than adding a dependency.
5. **Order the writes.** Reserve (create_new, write, `sync_all`) → provider call → settle.
   `sync_all` attempts to push content and metadata to disk and surfaces errors that a drop
   would hide [RS-PIMP-E05]; `sync_data` may skip metadata [RS-PIMP-E06], which is enough
   only if the record's existence is made durable some other way. Which file-system and
   directory-sync guarantees hold on the deployment target is an unknown; state it.
6. **Settle by replacement.** Write the new state to a sibling temporary name, `sync_all`,
   then `fs::rename` over the record: rename replaces an existing destination but not across
   mount points [RS-PIMP-E03], so keep the temporary file in the same directory.
7. **Handle `AlreadyExists`.** Read the stored fingerprint. Equal: return the existing
   operation (pending or settled) without a provider call. Different: return a conflict
   error; never return the stored receipt. Unreadable or unknown format: hold pending.

## 5. Defective case

```rust
fn submit(dir: &Path, key: &str, req: &Req, psp: &Psp) -> io::Result<Receipt> {
    let receipt = psp.debit(req)?;                       // (1) provider first
    let path = dir.join(format!("{key}.intent"));
    if path.exists() {                                   // (2) check-then-create race
        return read_receipt(&path);                      // (3) never compares req.amount
    }
    fs::write(&path, receipt.to_bytes())?;               // (4) truncating, unsynced
    Ok(receipt)
}
```

Mechanisms. (1) A crash after `debit` leaves no record; the restart charges again. (2) Two
workers both see no file and both call the provider. (3) A retry with 210.00 under a key
settled for 120.00 returns the 120.00 receipt. (4) A crash during `fs::write` leaves a
truncated record that decodes as garbage or as empty.

## 6. Corrected approach

Change only the ordering and the binding.

```rust
fn submit(dir: &Path, key_hex: &str, req: &Req, psp: &Psp) -> io::Result<Outcome> {
    let fp = fingerprint(req);                           // canonical bytes, named digest
    match reserve(dir, key_hex, &fp)? {                  // create_new + write + sync_all
        Reserve::Conflict => return Ok(Outcome::KeyReusedWithDifferentPayload),
        Reserve::Same(op) => return Ok(Outcome::Existing(op)), // pending or settled; no call
        Reserve::New => {}
    }
    match psp.debit(key_hex, req) {                      // key reaches the authority
        Ok(r) => { settle(dir, key_hex, &fp, &r)?; Ok(Outcome::Settled(r)) } // temp + rename
        Err(e) if e.is_definite_rejection() => Ok(Outcome::Rejected(e)),
        Err(_) => Ok(Outcome::Pending),                  // unknown: never Failed, never a new key
    }
}
```

Edit steps: add `reserve` and `settle`; make `key_hex` a hex or otherwise path-safe encoding
of the key so a hostile key cannot traverse out of `dir` (design judgment); change the
return type to an enum that can say `Pending`; delete every `exists()` precheck. Cost: two
fsyncs per operation. Remaining assumptions: the provider deduplicates on the key within a
stated window; a rename on the target file system is atomic for readers (the std page does
not state atomicity, so this stays an assumption to disclose).

## 7. Validation steps and expected behaviour

Add these tests in the module's existing test file, using `std::env::temp_dir()`-based
directories and a fake provider with an effect log.

1. Before the change, write the tests and run `cargo test <module> -- --nocapture`. Expected:
   the changed-amount test fails with the stored receipt returned, and the crash test fails
   because the log has an effect with no record.
2. After the change run `cargo test`, `cargo clippy --all-targets -- -D warnings` and
   `cargo fmt --check`. Expected: all green.

| Test | Expected |
|---|---|
| Same key, same payload, twice | One effect in the log; the second returns `Existing` |
| Same key, changed amount | Conflict; no effect for the new amount |
| Fake provider panics after accept; rerun submit | One effect; record found; no second call |
| Two threads, one key | One effect; the loser returns `Existing` or `Pending` |
| Pre-existing truncated record | Held pending, not overwritten, not treated as new |

Negative probe: temporarily swap `create_new(true)` for `create(true)` and confirm the
two-thread test fails; restore it. Symptoms of a bad implementation: `exists()` before a
create, `DefaultHasher` or `HashMap` iteration inside the fingerprint, a provider call above
the reserve, or `Failed` set from a transport error. `rg` for these names finds them fast.
Limit: the fake proves ordering in this process model, not the provider's contract or disk
power-loss behaviour.

## 8. Valid and ambiguous cases

- **Valid:** two invoices for the same customer and amount with separate keys, each minted
  at intent creation. Two records and two effects are correct.
- **Valid:** a record file that already exists with the same fingerprint after a restart.
  Resume from its state; do not overwrite it.
- **Ambiguous:** whether the key may be reused after a business-level cancel. One fact
  resolves it: the domain owner's written rule. Until then keep the conflict behaviour.
- **Ambiguous:** whether `sync_data` is enough. The fact that resolves it is whether the
  record's size or directory entry matters for recovery on the target file system; if it is
  unknown, use `sync_all`.

## 9. Recovery implications

- A crash after reserve and before the call leaves a pending record with no provider
  effect; recovery follows the lookup rules in the companion guide.
- A reservation file written before this change does not exist, so old in-flight
  operations have no fingerprint; treat them as pending reconciliation, not as new.
- A bad deploy of this change is rolled back by reverting the diff, but records written
  under the new format stay on disk; readers must keep decoding them. Forward repair is
  reconciliation by key, performed by the change owner, never a delete of record files.
- Leftover `.tmp` files are never read as records; cleaning them is a manual, reviewed step.

## 10. Sources and evidence limits

Cited: exclusive create [RS-PIMP-E01] [RS-PIMP-E02]; replacement rename and its limits
[RS-PIMP-E03] [RS-PIMP-E04]; syncing [RS-PIMP-E05] [RS-PIMP-E06]; hash instability
[RS-PIMP-E07]; byte order [RS-PIMP-E08] [RS-PIMP-E09]. Design judgment, not cited: the
digest choice, path-safe key encoding, SQL equivalents, and the rule that a transport error
is never `Failed`. Volatile: std page wording for Rust 1.100.1. Open: directory-fsync and
rename-atomicity guarantees on the deployment file system, and the provider's key scope.
