# Operation identity and ambiguous outcomes

## 1. Failure this addresses

A service submits an invoice debit to a payment provider and the call times out. The
customer pays for this. A retry debits them a second time. Or a retry that carries a changed
amount gets the first attempt's receipt back, so a 210.00 invoice is recorded as charged when
only 120.00 ever ran. Or an operator marks the debit as failed because the reply was lost,
and a manual re-charge follows. Finance then pays for the reconciliation, and support pays
for the refunds.

The misleading signal is a green "idempotency" test. It resends an identical request, in one
process, within seconds, against a local table. That exercises none of the windows where a
protection ends.

Decision supported: **for each operation that changes money or another business quantity,
what identity makes a repeat the same intent, which party is the authority for the external
effect, how long each protection holds, and what the service may report while the outcome
is unknown.**

## 2. Applicability

- Rust services that send a side-effecting request to a system they do not control (payment
  provider, ledger service, partner API, broker), or that write a durable record a retry
  could repeat. For a purely local effect, the rows on identity, payload binding and lost
  replies (section 3) still apply; the rows on the external authority and the provider's
  windows do not.
- Execution mechanics are out of scope here: who owns a task after a timeout, and what a
  `select!` dropped. Those go to `rust-async-concurrency-agent`, which checks the code
  against the invariant below. Rollback across a status-format change goes to
  `rust-operational-reliability-agent`. Whether the tests establish the invariant goes to
  `rust-verification-agent`.
- Provider semantics (key scope, retention window, behaviour on a reused key with a
  different body) vary by provider and API version. None is on this board's source
  allowlist. Each is **unknown** until the integration owner supplies the provider's
  contract for the version in use.
- Trigger: a retry, timeout, idempotency key, outbox, "exactly once", or a status such as
  `Failed` set from a transport error. Exclusion: read-only calls and effects that are
  harmless to repeat. State the reason those are harmless.

## 3. Invariant

For each authorized intent there is at most one intended debit, and every response describes
the intent that was requested.

| Rule | Observable failure | Owner |
|---|---|---|
| A retry of an intent reuses its key; a new authorized intent gets a new identity | Two debits for one intent, or one debit standing in for two intents | Domain owner defines "same intent" |
| A key is bound to a payload fingerprint; reuse with a different fingerprint is a conflict | A response whose receipt was produced for a different payload | Service owner |
| The authority for the external effect is named; the local ledger records intent and observations | A local `Failed` row while the provider shows a debit | Integration owner, from the provider contract |
| A lost reply alone establishes nothing; the operation waits in pending reconciliation | `Failed`, or a fresh debit, after a timeout or reset | Domain owner |
| Each protection states its scope and when it ends (provider retention window, local key retention) | A retry after a window closes creates a second debit | Domain and integration owners |

Local uniqueness constrains the local table. It cannot show what an external system did.

## 4. Decision procedure

1. **Identity.** Find who mints the key, and when. A key minted by the client per intent,
   before the first attempt, and reused on every retry, carries identity. A key minted per
   attempt does not, and no server-side control can restore it. Stop and report that.
   Confirm that a second legitimate purchase gets a new identity, so it is not collapsed
   into the first.
2. **Payload binding.** List the fields that change the business effect: amount, currency,
   payer, payee, and the line items if they are billed. Exclude trace ids and timestamps.
   The payload fingerprint is a stable digest over a canonical encoding of exactly those
   fields. Rust trap: `std::hash::DefaultHasher` output "should not be relied upon over
   releases" [RS-DOM-E16]. A `HashMap` iterates in arbitrary order and is randomly seeded
   [RS-DOM-E17]. A fingerprint computed with either can change across a toolchain upgrade
   or a restart. Every honest retry after a deploy then looks like a conflict. Use a named
   cryptographic digest over a canonical encoding (design judgment).
3. **Authority.** If the effect leaves the process, name the system that answers "did this
   debit happen?" and the lookup that asks it. The local ledger is not that authority.
4. **Windows.** Map each failure window to the protection that covers it, and where that
   protection ends:

   | Window | Protection | Ends at |
   |---|---|---|
   | Two workers race on one key | Atomic local insert-if-absent and an in-flight lease, so the loser reports pending instead of sending; the provider's serialization of same-key requests as a backstop | Lease expiry; provider retention |
   | Crash after the provider accepts, before the local commit | Provider lookup by key before any resubmission | Provider retention window |
   | Retry after the provider's retention | None automatic | Pending reconciliation, named owner |
   | Same key, changed amount | Fingerprint comparison | Local key retention |

   Local key retention must outlast both the client's longest retry horizon and the
   provider's retention. Otherwise a late retry finds no local record, becomes a new intent,
   and debits again.

5. **Unknown outcome.** Inside the provider's window, look the key up. Measure the window
   from the locally recorded time of the first send, less a clock-skew margin, never from
   the retry. A found record whose provider status is success is recovered as settled. A
   record still processing stays pending, and a declined one is a rejection. "Not found"
   means "never accepted" only when the provider documents its lookup as authoritative,
   consistent with acceptance, and scoped like the submit. Only then resubmit with the same
   key. Outside the window, with no such lookup, or with an attempt that may still be in
   flight to the provider, the operation stays pending reconciliation. Preserve the evidence:
   request, key, fingerprint, attempt times and raw provider replies. Do not retry blindly.
6. **Stop conditions.** No provider contract supplied: duplicate prevention is unproven
   beyond the local constraint, so say so. No business rule for a changed payload: offer two
   options and let the domain owner choose. One is a conflict error. The other treats the
   request as a new intent, which needs a new key. Do not invent the rule.

## 5. Defective case

Synthetic code; no real provider API is implied.

```rust
async fn submit_invoice(store: &Store, psp: &Psp, req: SubmitInvoice) -> Result<Receipt, ApiError> {
    if let Some(row) = store.find_by_key(&req.idempotency_key).await? {   // unique on key
        return row.receipt.ok_or(ApiError::InProgress);   // (1) never compares req.amount
    }
    store.insert_pending(&req.idempotency_key).await?;
    match psp.debit(req.account, req.amount).await {     // (2) provider never sees the key
        Ok(receipt) => { store.mark_done(&req.idempotency_key, &receipt).await?; Ok(receipt) }
        Err(_) => {
            store.delete(&req.idempotency_key).await?;    // (3) lost reply treated as failure
            Err(ApiError::Failed)
        }
    }
}
```

Failure mechanisms:

- **(1) Changed amount.** A settled key `K` for 120.00 is retried as 210.00. The stored
  120.00 receipt is returned, and the caller records 210.00 as charged.
- **(2) + (3) Lost reply.** The provider accepts the debit, and the reply times out. The row
  is deleted and `Failed` is returned. The client retries with `K`. The local constraint
  passes, because the row is gone. The provider debits again, because it never saw a key.
  Local uniqueness held at every step and prevented nothing.

## 6. Corrected approach

Change one property: identity is carried end to end and bound to the payload. A lost reply
is reported as pending.

```rust
async fn submit_invoice(store: &Store, psp: &Psp, req: SubmitInvoice) -> Result<Submission, ApiError> {
    let fingerprint = Fingerprint::of(&req.effect());   // canonical bytes, named digest
    match store.reserve(&req.idempotency_key, &fingerprint).await? {  // atomic insert-if-absent
        Reserved::New => {}
        Reserved::Existing(op) if op.fingerprint != fingerprint => {
            return Err(ApiError::KeyReusedWithDifferentPayload);       // conflict, not replay
        }
        Reserved::Existing(op) if op.lease_active() => {                  // another attempt in flight
            return Ok(Submission::Pending { key: req.idempotency_key });
        }
        Reserved::Existing(op) => return reconcile(store, psp, op).await, // settled or pending
    }
    match psp.debit(&req.idempotency_key, req.effect()).await {        // key reaches authority
        Ok(receipt) => Ok(Submission::Settled(store.settle(&req.idempotency_key, receipt).await?)),
        Err(e) if e.is_definite_rejection() => Err(store.reject(&req.idempotency_key, e).await?),
        Err(_) => Ok(Submission::Pending { key: req.idempotency_key }),  // unknown, not failed
    }
}
```

`reserve` durably records the time of the first send and an in-flight lease with the
record, and the lease outlives the provider call's timeout. `reconcile` follows step 5 of
the decision procedure: look up while inside the provider's window, recover a success
record, resubmit with the same key only on an authoritative not-found with no attempt in
flight, and otherwise keep the operation `Pending` for the reconciliation owner.

Cost: one column, one digest per request, a provider lookup per ambiguous retry, and an
operator-visible pending queue.

Remaining assumptions, each **unknown** until supplied:

- The provider honours the key, with a documented scope and retention, and serializes
  concurrent requests that carry the same key.
- The provider's lookup by key is authoritative and consistent with acceptance.
- The provider rejects a body mismatch, or at least returns the original result.
- `is_definite_rejection` matches the provider's documented error codes.
- Local key retention outlasts the client's retry horizon and the provider's retention.
- An expired lease stands in for "nothing in flight"; it does not prove it. A request that
  stalls past its lease and reaches the provider late is caught only by the provider's
  deduplication, so only inside the provider's retention.

## 7. Validation steps and expected behaviour

Use a deterministic fake provider that keeps its own effect log of debits, independent of
what it returns. Inject an interruption after each transition (reserve, provider accept,
local settle, response) and replay concurrent submissions. Never contact a payment system.

| Case | Expected |
|---|---|
| Reply lost after accept, retry inside retention | One debit in the log; the retry returns `Settled` with the original receipt |
| Reply lost after accept, retry after retention | One debit; the retry returns `Pending`; no resubmission |
| Retry exactly at the provider's retention, then one tick past it | At the boundary the retry is still inside, so the first row applies; one tick past, the second row applies. The service's window never exceeds the provider's |
| Crash before the provider call, retry inside retention | Lookup finds nothing; one resubmission with the same key; one debit |
| Same key, changed amount, at every interruption point | Conflict; no debit for the new amount; the stored receipt is not returned |
| Two concurrent submissions with one key, every interleaving | One debit |
| The same race with the fake's same-key serialization switched off | The loser returns `Pending` and makes no provider call; one debit. Without this row the provider's backstop hides a missing lease or a non-atomic insert |
| Local key retention shorter than the client's retry horizon (configuration check) | Rejected at startup or in review; a late retry must never find no record |
| Two intents, same amount, different keys | Two debits; neither is reported as a duplicate |

Mutation check: remove each protection in turn, then rerun. The protections are the
fingerprint comparison, the key sent to the provider, the hold after retention, a service
window no longer than the provider's, resubmission of a never-sent intent, the lookup
before any resubmission (visible only when the fake answers a same-key resubmission without
a receipt), the in-flight lease, key reuse on retry, and identity from the key rather than
the payload. Each removal must fail the row that
names it. A removal that every row still passes means the suite cannot see that protection.
A pass shows the protocol holds in the fake. A fake with an atomic, consistent provider
cannot show the hazards of an eventually consistent lookup or a processing status. It shows
nothing about the real provider's semantics.

## 8. Valid and ambiguous cases

- **Valid (control):** same key, same fingerprint, and the provider's lookup confirms success
  inside its documented window. Return the original receipt with no fresh debit. Do not
  report a finding.
- **Valid:** two invoices of the same amount for the same customer, each with its own key
  minted per intent. Two debits are correct, and flagging them as duplicates is the error.
- **Ambiguous:** whether the provider scopes keys per account or per merchant. The fact that
  resolves it is the provider's documented key scope and retention for the API version in
  use.
- **Ambiguous:** whether a changed payload should be a conflict or a new intent. The domain
  owner's rule resolves it. Until then, report both options.

## 9. Recovery implications

- **Containment:** turn off automatic resubmission for ambiguous outcomes, and keep the
  pending queue visible to operators.
- **Reconciliation:** match the provider's settlement records against local intents by key,
  both inside and beyond retention. The named owner resolves each pending operation.
  Duplicates are refunded through the business process. No reviewer declares a transaction
  settled.
- **Compatibility:** adding `Pending` or a conflict state to a persisted status enum is a
  format change, and an older reader may not decode it. Apply the unknown-variant policy in
  [Public API and serialization compatibility](public-api-and-serialization-compatibility.md).
  Hand rollback to `rust-operational-reliability-agent`.
- The fix does not repair past duplicates. Recover forward, by reconciling, and never by
  rolling back.

## 10. Sources and evidence limits

- `DefaultHasher` output is not stable across releases: [RS-DOM-E16]. `HashMap` iterates in
  arbitrary order with a random seed: [RS-DOM-E17]. Both were read for Rust 1.100.1.
  Re-check them against the project's toolchain.
- Not on the board's source allowlist, so not cited: provider idempotency documentation,
  general idempotent-API design guidance (a research lead only), and serialization-library
  behaviour. Every rule in sections 3 to 9 that does not cite a row is design judgment.
- Volatile: provider contracts. Refresh this reference when the provider's API version
  changes.
- Unresolved: canonical encoding choices per serialization format, and HTTP status semantics
  for a conflict or a pending result.
