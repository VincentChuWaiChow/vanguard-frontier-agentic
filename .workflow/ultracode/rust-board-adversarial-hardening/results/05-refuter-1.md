# Result 05: Refuter 1

Transcribed verbatim from the read-only Opus refuter's handback. Line numbers refer to
the tree at the time of that pass, not to the final tree. Dispositions are in
`integration.md`.

I found real defects. The worst is that the model suite lets an unsafe mutant survive, and that mutant targets the riskiest claim in the new reference: "Not found means the provider never accepted it, so resubmit". The model tests pass (5/5) when run as is. I did not fix anything (read-only).

## Findings

**1. should-fix (close to blocker): stated as fact, but it is an assumption.** `skills/rust/rust-domain-api-correctness/references/operation-identity-and-ambiguous-outcomes.md:82-85`
- "Not found means the provider never accepted it" is true only if four things hold:
  - the provider's lookup is authoritative and read-your-writes consistent;
  - the lookup uses the same key scope as submit;
  - the window is measured on the provider's clock from its own start point;
  - a request still in flight to the provider cannot show up later.
- Failure: the provider record has already expired, or lookup is eventually consistent, or retention starts earlier than the service assumes. The lookup returns not found, the service resubmits with the same key, and the provider no longer deduplicates it. Result: a second debit.
- Also: "A found record … is recovered as settled" never checks the record's status. A provider record in processing or declined state would be reported as `Settled`.
- Fix:
  - Make the rule conditional.
  - Add to the §6 assumptions (151-156): lookup is consistent and authoritative; the provider deduplicates concurrent same-key submits; the window is measured from the locally recorded time of the first send, with a skew margin.
  - Recover as settled only on a found record whose status is success.

**2. should-fix: the window table credits the wrong protection.** `…ambiguous-outcomes.md:77` and `:134`
- The corrected code sends `Reserved::Existing(op)` straight to `reconcile`. A second worker racing an in-flight first one therefore looks up, gets not found, and resubmits. The local insert-if-absent prevents nothing here. Safety rests entirely on the provider atomically deduplicating concurrent requests with the same key, and that is not listed as an assumption.
- The defective code's `InProgress` state was the right idea and was dropped.
- The "Ends at" entry, "Local insert only", is not an end point.
- Fix: add an in-progress lease (return `InProgress`/`Pending` while another worker holds it). Alternatively, credit the provider's dedup and list it as an assumption.

**3. should-fix: the retention assumption is too weak.** `…ambiguous-outcomes.md:79` and `:156`
- Row 3 ("Retry after the provider's retention → Pending") works only if the local record still exists at retry time.
- With local retention equal to the provider's, which §6 states as sufficient ("at least as long"), a retry after both windows finds no row. It becomes a new intent and a second debit.
- Fix: local key retention must be at least the client's maximum retry horizon, and strictly longer than the provider's retention.

**4. should-fix: the scope statement is wrong.** `…ambiguous-outcomes.md:25-26`
- "For a purely local effect, only payload binding … applies" is false. Row 1 (reuse the key on retry; a new intent gets a new key) and row 4 (a lost reply is not a failure) apply to local commits too. A client that mints a key per attempt duplicates a local write as well.
- Fix: say that rows 3 and 5 (external authority, provider windows) do not apply.

**5. should-fix: a mutant that survives the model.** `tests/rust-board-suite/test_retry_protocol_model.py:91,201`
- Mutant: the service's window is longer than the provider's, e.g. `now - rec["t"] > RETENTION + 4`.
- The only delays tested are 1 and 15, so it survives: at 15 it still returns pending.
- At delay 12 it fails:
  1. `lookup` returns None, because the provider record expired at 10.
  2. The service believes it is still inside the window and resubmits.
  3. `Provider.submit` debits again.
  4. Two debits for op1.
- Fix: test delays `RETENTION` and `RETENTION+1`, and add this mutant to the table.

**6. should-fix: a second surviving mutant, and a model gap.** `test_retry_protocol_model.py:74`
- Making the local insert non-atomic (a `yield` between `get` and insert) survives every race. Both workers submit key `k1`; the provider deduplicates or rejects with a conflict, so no invariant breaks. This confirms finding 2.
- The model's `Provider.submit` and `lookup` are atomic and linearizable, so the model cannot represent the finding-1 hazards. The docstring should say so.
- Liveness gap: a mutant that returns pending on every not-found (never resubmits) also survives. The "resubmit" rule in the reference is therefore unverified.

**7. nit: dead or spurious checks.** `test_retry_protocol_model.py:87-88,143-144`
- The fingerprint check after `lookup` is unreachable under any config the suite runs: `bind_payload` returns earlier, and in the `bind_payload=False` mutant the record always carries the first request's fingerprint. Removing it survives.
- `settled-only-by-own-debit` fires spuriously in the `dedup_by_fingerprint` mutant, for op1 as well as op2, because receipts carry the fingerprint in place of the key. It never kills a mutant on its own. It is not vacuous, just not load-bearing.

**8. nit: DOM-VAL-02's evidence slightly contradicts the reference.** `tests/fixtures/rust-board-evals/inputs/DOM-VAL-02.json`
- The fingerprint comment lists "amount, currency, payer, payee" and leaves out line items. The reference (§4.2) says to include billed line items, so an agent applying it could reasonably flag this, which weakens "valid".
- The trace has the provider returning the service's `fp=9f2c..`, which a provider would not know unless the service sent it.
- Fix: state that the invoices carry no billed line items, and attribute the fingerprint to the local record.

**9. should-fix: a new routing keyword misroutes.** `scripts/gen_rust_routing_fixtures.py:67` (and the taxonomy)
- "compile time" contains a space, so it is matched as a substring. Rust type-design questions often use it.
- Example: "Can the invariant be checked at compile time?" scores domain 1 and performance 1. Under the 0.8 threshold that becomes `parallel (2)` and adds the performance agent.
- "--timings", "CI minutes" and "cache restore" are low-risk.
- Fix: use "compile times" or "build time", or add a negative routing case for "at compile time".

**10. nit: a little duplicated narrative.** `cancellation-and-durable-effects.md:137-140` repeats the mechanism already in reference (1), §5(1) and §3 row 2 (a bare ON CONFLICT replaying another payload's receipt). It is short and hands off to the other agent, so this is acceptable.

## Checked and holds

- DefaultHasher and HashMap claims match the ledger wording; the "upgrade or restart" phrasing is accurate when read per item. I did not verify "Rust 1.100.1" against the live docs (no network).
- Reference (1) §9 "recover forward, never roll back" agrees with `rollout-and-state-recovery.md` and the unknown-variant policy in `public-api-and-serialization-compatibility.md`. I found no contradiction.
- Model:
  - No harness ground truth leaks into `Service`; it sees only key, fingerprint and time, and `op_of` stays in `World`.
  - Each of the six listed mutants is killed by its intended invariant: I traced `blind retry`, `retry mints new key`, `local uniqueness only`, `never reconcile` and `identity from payload`.
  - The correct config passes every scenario.
- Eval inputs:
  - None contains an agent id, kind, case id or rubric phrase.
  - DOM-DEF-03's reasoning follows directly from the code: the key is never passed to `psp.debit`.
  - OPS-DEF-03 hedges serde behaviour ("likely", "to confirm against the locked version") and correctly says the field and the variant are not equally compatible.
- Routing:
  - Case 022 scores performance 2, build-release 0.
  - Case 023 scores build-release 2, performance 0.
  - The handoff matches `09-rust-build-release-agent.json:50` ("Build-time cost, compile-time budgets, and CI spend → performance-economics").
- I took nothing from memory; the user's saved preference for blunt, assumption-challenging review only shaped the tone.
