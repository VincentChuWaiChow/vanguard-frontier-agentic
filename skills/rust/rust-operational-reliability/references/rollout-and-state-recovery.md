# Rollout and state recovery

## 1. Failure this addresses

Version 2 ships, misbehaves, and the team rolls back to version 1. Version 1 now fails on
every request, or crash-loops at startup, because version 2 already changed persistent state:
it ran a schema migration, wrote records in a new serialization format, or stored an enum
variant version 1 has never seen. The rollback plan was "redeploy the previous image". A
previous binary is not a rollback plan when state has moved forward.

Decision supported: **after this release has run, can the previous artifact operate correctly
on the state it will find, and if not, what is the recovery path and has it been exercised?**

## 2. Applicability

- Any release that changes a database schema, a persisted or cached serialization format, a
  message format on a durable queue, or configuration that older binaries also read.
- Serialization behaviour (serde derive defaults, unknown-variant handling, tolerant readers) is
  **design judgment** in this reference. Serde documentation is not on this board's source
  allow-list. Confirm against the locked serde version and the format crate in use.
- Rollout mechanics (surge, canary percentages, traffic shifting) belong to the kubernetes or
  cloud provider boards. The exact artifact digest to roll back to belongs to
  `rust-build-release-agent`.

## 3. Invariant

| Window | Must hold |
|---|---|
| Mixed versions (during rollout) | Old and new binaries both read and write the shared state correctly |
| After rollout, before contract | The previous artifact can still start and serve on the migrated state |
| After contract (old format removed) | Rollback is declared impossible; roll-forward is the recovery path, and it has been rehearsed |

Every release states which window it is in, and the recovery claim matches that window.

## 4. Decision procedure

1. **List the state changes** in the release: migrations, new or changed persisted types, new
   enum variants, renamed fields or columns, changed defaults.
2. **For each change, ask whether the previous binary can read the new state.** Strict readers
   (exhaustive enums, rejecting unknown fields, required columns) fail. Tolerant readers
   (unknown fields ignored, a catch-all variant) may degrade instead. Which applies depends on
   the serde attributes and format crate (design judgment until checked).
3. **Find what a read failure does.** `expect` on a decode is a panic. With
   `panic = "abort"` the whole process terminates. With `"unwind"` it unwinds the task
   [RS-OPS-E06]. In a spawned request task the panic becomes a `JoinError` for whoever awaits
   it [RS-OPS-E02]. At startup it becomes a crash loop.
4. **Check the mixed-version window.** During a rolling update, old instances are still
   draining. Their in-flight async tasks are dropped at the next yield when the runtime shuts
   down [RS-OPS-E05], and started blocking work runs to completion while shutdown waits for it
   [RS-OPS-E04]. Those old instances can still write the old format *after* the migration ran.
5. **Classify each migration** as expand (additive, old readers unaffected), migrate (data
   copied or rewritten), or contract (old shape removed). Contract steps belong in a later
   release, after the rollback window closes.
6. **Require rollback evidence:** the previous artifact, by digest, started against state
   produced by the new one. Without that test, rollback is **unknown**, not "available".

## 5. Defective case

```rust
// v1 (currently deployed)
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OrderState { id: OrderId, status: Status, amount: i64 }

#[derive(Serialize, Deserialize)]
enum Status { Pending, Paid, Shipped }

fn load(raw: &[u8]) -> OrderState {
    serde_json::from_slice(raw).expect("corrupt order state")
}
```

```rust
// v2 (new release): runs at startup, then serves
migrate!("ALTER TABLE orders RENAME COLUMN amount TO amount_minor");
#[derive(Serialize, Deserialize)]
enum Status { Pending, Paid, Shipped, PartiallyRefunded }  // new variant
// OrderState gains `currency: Currency`; all cached blobs rewritten on read
```

Release plan: "rollback = redeploy v1 image". `[profile.release] panic = "abort"`.

Analysis:

1. **Schema contract in one step.** The rename runs at v2 startup. v1 queries `amount`, which no
   longer exists. Every v1 query fails, and during the rollout v1 instances that are still
   draining fail too [RS-OPS-E05].
2. **Format moved forward.** Blobs rewritten by v2 contain `currency`. v1 rejects unknown
   fields, and it will most likely reject `PartiallyRefunded` as an unknown variant (design
   judgment about serde derive defaults).
3. **Failure mode is a crash loop.** `load` panics. With `panic = "abort"`, each panic
   terminates the process [RS-OPS-E06], so v1 crash-loops as soon as it reads one new record.
4. **No rollback evidence.** Nobody started v1 against v2 state. The plan assumes the old
   image restores the old system. It restores only the old code.

## 6. Corrected approach

Rolling back faster does not help, and neither does "restore the database backup". A restore
discards every order written since the migration. That is a business decision with data loss,
not a rollback. Instead, split the change across releases:

| Release | Change | Rollback to previous |
|---|---|---|
| v1.1 | Dual-read: accepts the new field and unknown variants (tolerant reader); still writes old format | Safe: v1 state unchanged |
| v2.0 | Expand: add `amount_minor`, dual-write both columns; write new format; read both | Safe to v1.1, which reads both |
| v2.1 | Backfill `amount_minor`; readers prefer it | Safe to v2.0 |
| v2.2+ | Contract: drop `amount`, after the rollback window is closed by an owner decision | Rollback impossible: roll forward only |

Additional requirements:

- Decode failures return a typed error, are counted, and quarantine the record. They do not
  panic the process. Whether `panic = "abort"` stays is a separate, deliberate choice
  [RS-OPS-E06].
- The release record names the rollback target by artifact digest (`rust-build-release-agent`)
  and the last release it is compatible with.
- Once a contract step ships, the recovery plan says "roll forward". It names the fix-forward
  owner and the time needed to build and deploy a patched v2.

## 7. Validation steps and expected behaviour

Nothing was run by this skill. The release owner runs these on a production-like copy of state.

| Property | Test / command | Expected |
|---|---|---|
| Previous artifact reads new state | Run v2 against a state copy, stop it, start the v1.1 digest on that state | v1.1 starts and serves; reads of new records succeed or degrade as designed |
| Mixed versions | Run v1.1 and v2.0 concurrently against one store under write load | No decode errors; rows last written by v1.1 have `amount_minor` absent or stale, and the v2.1 backfill, run once no v1.1 instance still writes, corrects them (a DB-side sync, if added, must be stated in the v2.0 row) |
| Decode failure contained | Insert one malformed record | Typed error counted and record quarantined; process keeps serving |
| Roll-forward rehearsed | Time a patch build and deploy of v2 | Duration recorded against the agreed recovery objective |
| Migration reversibility | Classify each migration as expand, migrate, or contract | No contract step in the same release as its expand |

## 8. Valid and ambiguous cases

- **Valid:** a release that only adds a nullable column the old binary never selects, and
  writes no new formats. Rollback is safe. Record the evidence briefly and move on.
- **Valid:** an irreversible migration with an explicit "roll forward only" plan, a named owner,
  and a rehearsed patch path. Not every change can be made reversible, but the plan must say so.
- **Ambiguous:** a cache that v2 rewrites in a new format, where v1 would treat decode failures
  as cache misses. Rollback may be safe, at the cost of a cold cache under load. Whether that
  load is acceptable is a capacity question for `rust-performance-economics-agent`.

## 9. Recovery implications

- If v1 has already crash-looped on v2 state, the fastest safe path is usually forward: a v2
  patch, or a v1.1 that dual-reads. Restoring a backup loses writes made since the migration,
  so the data owner must approve it.
- Records quarantined during the incident need reconciliation by the domain owner
  (`rust-domain-api-correctness-agent`), not silent deletion.

## 10. Sources and evidence limits

- Panic strategy consequences: [RS-OPS-E06]. Panics in spawned tasks surface as `JoinError`:
  [RS-OPS-E02]. Draining instances drop async tasks at yield and wait on blocking work:
  [RS-OPS-E05] [RS-OPS-E04].
- Not established by any source here: serde or serde_json behaviour for unknown fields and
  variants (design judgment; check the locked versions), database migration semantics for a
  given engine, and rollout controller behaviour. Rollback safety is a measured result only once
  the test in section 7 has been run.
