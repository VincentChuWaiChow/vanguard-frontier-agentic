# Result 06: Refuter 2

Transcribed verbatim from the read-only Opus refuter's handback. Line numbers refer to
the tree at the time of that pass, not to the final tree. Dispositions are in
`integration.md`.

All 7 fixes hold. I also found 4 should-fix defects and 4 nits; none is a blocker. Two of the should-fixes are mutants that survive the model, and I checked both by running them. Both commands passed: `python3 -m unittest tests/rust-board-suite/test_retry_protocol_model.py` (5 tests OK) and `gen_rust_routing_fixtures.py --check` (30 cases agree). I edited no repo files. Every mutant ran in memory from a scratch script.

D = skills/rust/rust-domain-api-correctness/references/operation-identity-and-ambiguous-outcomes.md
M = tests/rust-board-suite/test_retry_protocol_model.py

| # | Verdict | Evidence |
|---|---|---|
| 1 | FIXED | D:87-95. The window starts at the first send, less a skew margin. Only a success record settles and processing stays pending. Not-found counts only when the lookup is authoritative, consistent and same-scope. |
| 2 | FIXED | D:78 (lease plus provider serialization, "Lease expiry; provider retention"); D:143-145 returns Pending when the lease is active; D:166-168 lists both assumptions. |
| 3 | FIXED (text only) | D:83-85, D:171. No test or model covers it; see nit F. |
| 4 | FIXED | D:24-27 |
| 5 | FIXED | Delays include RETENTION and RETENTION+1 (M:208). Both new mutants (M:263-266) are killed by their intended invariants. The check after the lookup is gone (M:91-95). The docstring states the assumptions (M:12-16). |
| 6 | FIXED | DOM-VAL-02 input: client.txt says "no billed line items"; the trace says "matches the local record"; the contract states serialization and strongly consistent lookup. The expected file's reasoning item 3 names the missing lease. |
| 7 | FIXED | taxonomy.json:108 uses "compile times"; case 024 exists. Probe: "Can the invariant be checked at compile time?" routes only to rust-domain-api-correctness-agent. |

**New findings**

**A. should-fix: D:156-159 contradicts the rest of the reference.** It says `reconcile` will "recover only a successful record, and otherwise keep the operation `Pending`". That rules out the resubmission that step 5 (D:92-93), the §7 row at D:184 and the model's `resubmit_unsent` mutant all require. A reader who follows §6 never completes an intent that was never sent.
Fix: "...recover a success record; resubmit with the same key only on an authoritative not-found with no attempt in flight; otherwise `Pending`."

**B. should-fix: the "lookup before resubmission" protection survives mutation.** At M:91, replace `found = self.provider.lookup(ident, now)` with `found = None`. Then `all_violations(Config()) == set()`. The model's provider returns the original receipt when the same key and payload are resubmitted, so the lookup is redundant there. The D:79 protection is never tested. D:189-192 leaves it out of the mutation list, and the docstring claim at M:17 overstates coverage: "never reconcile" removes the lookup and the resubmission together.
Fix: add a provider mode that answers a same-key resubmission with a duplicate or in-progress error and no receipt. Then add the mutant "resubmit without lookup", killed by `known-outcome-is-recovered`. Otherwise, state the gap in the docstring and in D §7.

**C. should-fix: the race row cannot detect a missing lease or a non-atomic insert.** At M:80-83, insert `yield 'gap'` between the `get` and the insert. Result: no violations, because the provider's serialization alone prevents the double debit. The docstring admits the lease is not modelled. But the D:186 row "Two concurrent submissions… One debit" would also pass against any fake provider that serializes, so the lease at D:78 has no test that can fail.
Fix: D §7 race row: run it with same-key serialization in the fake turned off. Expected: the loser returns `Pending` and makes no provider call.

**D. should-fix: an assumption reads as a mechanism.** D:143-146 and D:156 treat an expired lease ("outlives the provider call's timeout") as proof that no attempt is still in flight. A request that timed out locally can still be delivered and accepted later. D:93-94's "attempt that may still be in flight" cannot be established locally. Safety then rests entirely on provider deduplication within retention.
Fix: say that lease expiry is a stand-in for "nothing in flight", and that late delivery is covered only by the D:166-167 assumption. Name that dependency in the assumptions list.

**E. nit: skills/rust/rust-async-concurrency/references/cancellation-and-durable-effects.md:57-58.** "Retry is safe only if idempotent under a key the caller resends" has no retention bound, which D:80 and D:83-85 do. Line 180 ("both responses reference the same receipt") holds for a local DB, but under D's lease design the loser gets Pending. Mark both as local-scope and point to D §4.

**F. nit: D:88 and the model's coverage.**
- The first-send time must be recorded durably before sending (at `reserve`). Otherwise a crash between send and record loses the window start.
- Item 3 (local key retention) has no §7 row, and the model's ledger never expires, so no mutant covers it.
- D:183's "exactly at… same as the two rows above" doesn't say which row applies at the boundary. In the model, a retry at exactly the retention limit is still inside the window.

**G. nit: routing recall.** "Is compile time cost acceptable for this generic API?" now comes back `unclassified`, so singular build-cost wording is lost. Consider adding "compile-time cost" or "build time" as keywords.

**H. nit: leading eval inputs.** OPS-DEF-03's v2.3 code comment "no deny_unknown_fields; InvoiceStatus has no catch-all variant" hands the agent the deciding fact. DOM-VAL-02's comment "sha256 over canonical amount, currency, payer, payee" does the same for the fingerprint check. Neither leaks a label, but both lower the difficulty. The evals README (line 44) already says these cases are not independent of the reference.

The mutant probe script is /tmp/claude-0/s/855594535651/scratchpad/mut.py. It reads the test file and runs mutants in memory only.
