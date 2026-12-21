# Mixed-version reads and recovery

## 1. Failure this addresses

A deploy changes the stored operation record (a new state, a new field, a new migration
column) while the previous binary still reads and writes the same store. The old reader hits
the new state and either crashes the recovery loop or, worse, treats the unfamiliar record as
absent and submits the operation again. Separately, a restart runs a recovery pass that sees
a `pending` record and resubmits under a fresh key because the lookup helper returns
`None` on any error. Either path produces a second external effect, or a stall that nobody
sees until reconciliation.

The misleading signal is a migration test that runs on an empty store and a recovery test
whose fake provider always answers cleanly. Neither exercises an old reader on a new record,
a lookup that errors, or a record the reader cannot classify.
Decision supported: **how to edit the record format, migration file and recovery pass so
that no reader ever turns "I cannot read this" into "this does not exist".**

## 2. Applicability

- Rust, `std::fs` and byte-level records; the byte-order and replace-by-rename facts are cited
  in the ledger for Rust 1.100.1. A SQL store follows the same ordering, but engine
  semantics are not on this ledger: design judgment.
- Applies when a task touches a record schema, a state enum written to storage, a migration
  file, or the startup recovery pass. Exclusion: a purely in-memory type; then use the
  domain skill's serialization guide for public types.
- A migration is authored and tested locally only. Running it against a live database or
  contacting the provider is the change owner's step and is never performed here.
- Compatibility judgment (which rollout order the business can tolerate) belongs to the
  reviewer; this guide supplies the edits and the probes.

## 3. Invariant

Every reader classifies every record as exactly one of: **settled**, **rejected**,
**pending-known**, or **hold** (cannot classify). Only an authoritative provider answer moves
a record out of pending, and `hold` is never read as "not found". Observable failure: a
record exists on disk or in the table and a recovery pass issues a provider submit for its
key without a prior authoritative lookup. Owner: the persistence module.

## 4. Decision procedure

1. **Inventory the readers.** List each function that decodes the record and each binary that
   may run during the deploy. Include the recovery pass. Missing evidence of a reader means
   it is unknown, not absent; treat the change as mixed-version.
2. **Give the record a format tag.** The first field is an explicit version (a byte or a
   string such as `v1`). Fixed-width integers use `to_le_bytes`/`from_le_bytes`, never native
   order [RS-PIMP-E08] [RS-PIMP-E09]. A record without a tag is "v0" and keeps decoding.
3. **Make decoding total.** The decoder returns `Known(record)` or `Unknown(raw_bytes)`; an
   unrecognised version, state or truncated body maps to `Unknown`, never to `Err` that the
   caller `unwrap_or(None)`s. In the recovery pass `Unknown` becomes `hold`: logged,
   counted, left on disk, not resubmitted.
4. **Order the change as expand, then switch, then contract.** Edit 1: readers learn the new
   form but writers still emit the old one. Edit 2 (a later deploy, flagged off by default
   here): writers emit the new form. Edit 3: remove the old form only after retention
   passes. Write only edit 1 unless the task states that every reader is already upgraded.
5. **Write the migration additively.** The file adds nullable or defaulted columns and
   backfills nothing the old reader depends on. A rename or type change is a copy plus
   dual-read, not an in-place alter. Name the file by the project's convention and add a
   local test that applies it to a store seeded with old-format rows.
6. **Write the recovery pass.** For each record in `pending` (including those older than
   the process): look the key up at the provider's authority; settled → settle locally;
   rejected → reject; processing → leave; authoritative not-found and no attempt in flight
   and still inside the provider's window → resubmit with the **original** key; anything
   else, including a lookup error → leave pending. Any lookup error is "unknown".
7. **Replace by rename, ignore leftovers.** State changes use write-temp, `sync_all`,
   rename-over [RS-PIMP-E03] [RS-PIMP-E05]; a crash mid-write leaves a `.tmp` sibling and
   the previous complete record. The scan skips `*.tmp` and reports them; it never decodes
   them as records. Rename behaviour at the edges differs by platform [RS-PIMP-E04], so keep
   the temporary file in the same directory and test on the target OS if it is not Linux.

## 5. Defective case

```rust
fn recover(dir: &Path, psp: &Psp) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let rec = match decode(&fs::read(&path).unwrap()) {
            Ok(r) => r,
            Err(_) => continue,                       // (1) unreadable => silently skipped
        };
        if rec.state == State::Pending {
            match psp.lookup(&rec.key) {
                Ok(Some(r)) => settle(&path, r),
                _ => psp.debit(&new_key(), &rec.req).map(|_| ()).unwrap_or(()), // (2)(3)
            }
        }
    }
}
```

Mechanisms. (1) A record in a newer format is skipped forever with no signal. (2) The
`_` arm covers both `Ok(None)` and `Err(_)`, so a lookup timeout triggers a debit. (3) The
new key means the provider cannot deduplicate against the first attempt: a second effect.

## 6. Corrected approach

Change only the classification and the lookup arms.

```rust
enum Read { Known(Record), Unknown }                  // decode is total
match decode(&bytes) {
    Read::Unknown => { held += 1; continue; }         // hold: keep file, report count
    Read::Known(rec) if rec.state != State::Pending => {}
    Read::Known(rec) => match psp.lookup(&rec.key) {
        Ok(Lookup::Settled(r)) => settle(&path, &r)?,
        Ok(Lookup::Rejected(e)) => reject(&path, &e)?,
        Ok(Lookup::NotFound) if rec.within_window(now) && !rec.attempt_in_flight() =>
            resubmit_with_original_key(&rec)?,        // the only resubmission
        Ok(_) | Err(_) => { pending += 1; }           // unknown: leave pending
    },
}
```

Cost: a held-record counter to monitor and a lookup per pending record at startup.
Assumptions to disclose: the provider's lookup is authoritative and consistent with
acceptance; `within_window` uses the persisted time of first send, not the clock at retry
(design judgment); `now` is injected so the pass is deterministic in tests.

## 7. Validation steps and expected behaviour

1. Add a `tests/fixtures/` (or module-local const) copy of an **old-format** record as raw
   bytes and a **future-format** record (higher version byte). Do not generate fixtures from
   the new encoder, or the test cannot catch an encoder drift.
2. Write the tests first and run `cargo test <module>`; expect red for the intended reason
   (the old reader unwraps, or the future record is skipped silently).
3. After the edit run `cargo test`, `cargo clippy --all-targets -- -D warnings`,
   `cargo fmt --check`. Expect green.

| Case | Expected |
|---|---|
| Old-format fixture | Decodes `Known`; recovery behaves as before |
| Future-version fixture | `Unknown`; counted as held; file untouched; no provider call |
| Lookup returns `Err` | Record stays pending; zero debits in the fake's effect log |
| Lookup `NotFound`, inside window, nothing in flight | One resubmission with the original key |
| Lookup `NotFound`, window expired | Stays pending; zero debits |
| `.tmp` leftover next to a complete record | Record used; temp reported; temp not decoded |

Negative probe: change the `Err(_)` arm to resubmit and confirm the lookup-error test
fails. Read a failure by the effect log, not the return value: a passing return with a
second logged effect is the bug. Limit: fixtures prove decoding only for the versions you
froze; they do not prove the real provider's lookup semantics.

## 8. Valid and ambiguous cases

- **Valid:** a pending record whose lookup returns processing. Leave it; check again later.
  Resubmitting here is the error even though "nothing settled yet".
- **Valid:** an additive nullable column that old readers never select.
- **Ambiguous:** whether `NotFound` is authoritative. The fact that resolves it is the
  provider's documented lookup consistency for the API version; without it, treat
  `NotFound` as unknown and hold.
- **Ambiguous:** whether any old binary is still running. The fact is the deploy
  inventory from the change owner; absent that, assume one is.

## 9. Recovery implications

- Containment: leave the writer flag off so only edit 1 ships; the held counter shows
  records the new reader could not classify.
- Rollback: reverting this diff restores the old reader, which may not decode records
  already written in the new form, so rollback is safe only while the writer flag stayed off.
- Forward repair: held and pending records are reconciled by key against provider
  settlement records by the change owner. No script here deletes or rewrites them.
- A migration already applied by an operator is not undone by a code revert; a reverse
  migration is a separate, reviewed file.

## 10. Sources and evidence limits

Cited: little-endian and native-endian bytes [RS-PIMP-E08] [RS-PIMP-E09]; rename replacing
the destination and its platform edges [RS-PIMP-E03] [RS-PIMP-E04]; `sync_all`
[RS-PIMP-E05]. Design judgment, uncited: the total decoder, expand/switch/contract
ordering, additive migrations, and treating any lookup error as unknown. Volatile: std
wording for Rust 1.100.1. Open: file-system rename atomicity on the target, and each
provider's lookup authority and retention.
