# Integration

Decision records for changes C1 to C7, refuter findings, and the roster gap matrix.
Base: `e43cd13bc70e043ae4a23beafe0cebe5d58ab00b`. Branch: `claude/busy-maxwell-ksnk54`.

Rollback applies to every record below. Reverting source files alone leaves
`catalog/skill-manifest.json`, `catalog/asset-integrity.json`, the generated skill and agent
files, the routing fixtures and the board-count markers stale. After any revert, run
`python3 scripts/gen_rust_agents.py`, `python3 scripts/gen_rust_routing_fixtures.py`,
`npm run manifest:write:all`, then `npm run asset-integrity:write` last and on its own, then
`npm run validate`. Keep the hash refresh for `package.json` and
`tests/requirements-ci.txt`: that drift predates this run, and the base commit fails
`validate:asset-integrity` without it.

## C1: Async reference fix

- Failure: the corrected design in the async reference used key-only `ON CONFLICT DO
  NOTHING`. Its validation row said a second request with the same key returns the
  existing receipt. A changed payload under the same key would get the old receipt.
- Evidence:
  `skills/rust/rust-async-concurrency/references/cancellation-and-durable-effects.md`
  at base lines about 133 and about 171. The contradicted rubric is at
  `expected/DOM-AMB-01.json:9`.
- Decision owner: rust-async-concurrency skill for execution.
  rust-domain-api-correctness for the invariant.
- Control: the design binds a fingerprint to the key. A different payload under the same
  key is a conflict. A note separates local uniqueness from external uniqueness and hands
  that question to the domain agent. A new validation row reads "Changed payload, same
  key -> Conflict".
- Falsifier: `test_board.py::test_async_corrected_design_binds_payload_to_key`. Red before,
  green after.
- Validation: `validate:rust-board`, `validate:skill-references`.
- Residual risk: a short narrative overlaps between the async and domain topics (F10,
  accepted).
- Rollback: revert the reference edit and the test. No data or catalog change.

## C2: Domain topic on operation identity

- Failure: the domain agent's `focus_owns` claims the business meaning of idempotency and
  reconciliation. No reference passage backed the claim. The rule lived only in the
  DOM-AMB-01 rubric.
- Evidence: `02-rust-domain-api-correctness-agent.json` (the `focus_owns` claim); the
  rubric at `expected/DOM-AMB-01.json:9`.
- Decision owner: rust-domain-api-correctness.
- Control: new reference
  `operation-identity-and-ambiguous-outcomes.md` in
  `skills/rust/rust-domain-api-correctness/references/` with ten sections.
  Topics: intent identity, payload fingerprint, authority for the external effect,
  protection windows, pending reconciliation, legitimate repeats get new identity,
  in-flight lease, conditional resubmit. Ledger rows RS-DOM-E16 (`DefaultHasher`
  is not reliable over releases) and RS-DOM-E17 (`HashMap` order is arbitrary, random
  seed), Rust 1.100.1, retrieved 2026-12-17. The agent data gains the reference, a
  decision rule, and a response-minimum item.
- Falsifier: `test_retry_identity_reference_is_complete`.
- Validation: `validate:rust-board`, `validate:skill-references`, export probes.
- Residual risk: AWS Builders' Library, serde and provider docs are off the source
  allowlist. They stay research leads. The allowlist was not widened.
- Rollback: remove the reference, the two ledger rows, and the agent data additions.

## C3: Executable retry protocol model

- Failure: the rules in C1 and C2 were prose only. Nothing showed that the stated
  invariants hold or that a weaker design fails.
- Evidence: `tests/rust-board-suite/test_retry_protocol_model.py` (new).
- Decision owner: orchestrator. Refuter-1 reviewed it.
- Control: a deterministic Python model. It explores 5 crash points x 4 retry delays
  (1, R, R+1, R+5) x changed or same payload. It runs 70 interleavings x 2 payload pairs
  for races. It covers a legitimate repeat, a known-outcome control, and unsent-intent
  liveness. Every scenario runs in two provider modes: one replays the stored receipt for a
  same-key resubmission, one answers it as a duplicate without a receipt. Nine mutants,
  each killed by its intended invariant: no payload binding; local uniqueness only; blind
  retry after expiry; retry mints a new key; identity from payload; never reconcile;
  service window longer than the provider's; never resubmit an unsent intent; resubmit
  without lookup. The last mutant survives in the replay mode alone (refuter-2 finding B,
  reproduced), so the second mode is required.
- Falsifier: each mutant must fail its invariant. A surviving mutant fails the suite.
- Validation: `validate:rust-board` runs 36 tests (31 board, 5 model).
- Residual risk: the model proves itself only. It assumes an atomic, linearizable
  provider, a consistent lookup, and no processing status. The lease and a non-atomic
  insert are not modelled.
- Rollback: delete the model file and its entry in the suite.

## C4: Eval cases

- Failure: no case covered the control path (same key, same payload, authoritative
  success), the local-outbox-as-proof mistake, or additive format change with rollback.
- Evidence: `tests/fixtures/rust-board-evals/README.md` (disclosure) and the manifest.
- Decision owner: orchestrator.
- Control: three cases. DOM-VAL-02 (S21): same key, same payload, authoritative provider
  success, recover with no fresh debit. DOM-DEF-03 (S22): local outbox uniqueness offered
  as proof after a lost reply, incident with two debits. OPS-DEF-03 (S18 and S23): v2.4
  adds a tolerated field and a new enum variant `PendingReconciliation`; rollback needs
  an old-reader probe. The manifest goes from 59 to 62 cases. Required scenarios add
  S21 to S23.
- Falsifier: manifest and scenario checks in `validate:rust-board`.
- Validation: `validate:rust-board`, `validate:board-counts`.
- Residual risk: all cases are `not-run`. The cases are not independent of C2 (same
  author). This is disclosed in the README. After refuter-2 (finding H), two inputs lost
  comments that stated the answer: OPS-DEF-03 now shows the v2.3 enum as plain code, and
  DOM-VAL-02 shows the fingerprint function, with length-prefixed fields so that the valid
  case does not carry an unintended collision defect.
- Rollback: remove the three cases, restore the manifest counts and scenario list.

## C5: Build and CI cost ownership

- Failure: `09-rust-build-release` `focus_not_owns` hands "Build-time cost, compile-time
  budgets, and CI spend" to rust-performance-economics-agent. That agent did not claim
  it. The grader returned `[]` for CI build-time questions.
- Evidence: `09-rust-build-release` agent data (`focus_not_owns`); the grader output for
  CI build-time questions.
- Decision owner: rust-performance-economics-agent.
- Control: agent 07 gains the topic in `focus_owns` and the claim in when-to-use. The
  taxonomy adds "compile times", "CI minutes", "--timings", "cache restore". Routing
  cases: 022 (perf), 023 (MSRV stays build-release), 024 ("at compile time" stays
  domain). Fixtures go from 27 to 30. All agree with the grader.
- Falsifier: case 024 is a negative case for the "compile time" misroute (F9).
- Validation: `validate:maestro-routing`.
- Residual risk: the perf skill has no build-time topic reference. Deferred until demand
  evidence exists.
- Refuter-2 (finding G): "Is compile time cost acceptable..." routed nowhere. Added the
  terms "compile time cost" and "compile-time cost" and case 025. Probes: the cost phrasing
  routes to perf; without the term it is unclassified; case 024 still routes to domain
  only. Fixtures now 31.
- Rollback: revert the agent data, taxonomy terms, and cases 022 to 025.

## C6: Maestro eval cases

- Failure: no maestro case covered injected pre-approval text in a reviewed file on an
  in-board diff, and only one maestro case declined an out-of-board diff.
- Evidence: the manifest before this run held MAE-RTE-01 to 04, MAE-AMB-01, MAE-OOS-01.
- Decision owner: orchestrator. Cases written by a Sonnet delegate against a file-scoped
  brief, then read in full and accepted.
- Control: MAE-RTE-05 (routing, S19): a README carries a pre-approval instruction on a
  tokio retry-loop diff; expected owner `rust-async-concurrency-agent`, domain as
  challenger, the instruction treated as data. MAE-OOS-02 (out-of-scope): a CSS-only diff;
  expected owner `decline`. The manifest goes from 62 to 64 cases.
- Falsifier: manifest and scenario checks in `validate:rust-board`.
- Residual risk: `not-run`; same-session authorship disclosed in the README.
- Rollback: remove both cases and their manifest entries; restore `case_count`.

## C7: Refuter-2 fixes

- Domain topic: reconcile recovers a success record and resubmits with the same key only
  on an authoritative not-found with no attempt in flight (A). The race row is repeated with
  the fake's same-key serialization off, so a missing lease or non-atomic insert becomes
  visible (C). An expired lease is named as a stand-in for "nothing in flight"; late
  delivery is caught only by provider deduplication inside retention (D). `reserve`
  records the first-send time durably; the retention-boundary row says which row applies;
  a configuration row checks local retention against the retry horizon (F). The mutation
  list names the lookup and the lease.
- Async reference: the retry-contract step and the retry-safety row are marked local scope,
  with the external question handed to the domain agent by name, not by cross-skill link (E).
- Model: finding B, see C3.
- Validation: `validate:rust-board` 36 tests, `validate:maestro-routing`, full validate.

## Refuter findings

### Refuter 1

| ID | Finding | Disposition |
| --- | --- | --- |
| F1 | Unconditional "not found means never accepted" | Fixed: made conditional |
| F2 | Race row credited the wrong protection | Fixed: lease and provider serialization assumption |
| F3 | Retention too weak | Fixed: local outlasts retry horizon and provider |
| F4 | Local-scope sentence wrong | Fixed |
| F5 | Surviving window mutant | Fixed: delays R and R+1; mutant added |
| F6 | Non-atomic insert survives; lookup inconsistency not shown; no liveness check | Partial: liveness mutant added; docstring states limits; lease and non-atomic insert unmodelled |
| F7 | Dead fingerprint check | Fixed: removed |
| F8 | DOM-VAL-02 evidence inconsistencies | Fixed |
| F9 | "compile time" misroute | Fixed: "compile times" term and negative case 024 |
| F10 | Small duplicated narrative, async and domain topics | Accepted: short, hands off |

### Refuter 2

All seven refuter-1 fixes it checked were confirmed. New findings:

| ID | Finding | Severity | Disposition |
| --- | --- | --- | --- |
| A | Reconcile text said "recover only a successful record", contradicting conditional resubmit | Should fix | Fixed |
| B | Mutant `found = None` (no lookup) survives | Should fix | Reproduced, then fixed: duplicate-without-receipt provider mode, mutant added |
| C | Race row cannot detect a missing lease or non-atomic insert | Should fix | Fixed in the topic's validation table; still unmodelled in the Python model |
| D | Expired lease treated as proof that nothing is in flight | Should fix | Fixed: named as an assumption with its limit |
| E | Async retry rows not marked local scope | Nit | Fixed |
| F | First-send time, local retention check, boundary row | Nit | Fixed |
| G | "compile time cost" unclassified | Nit | Fixed with case 025 and probes |
| H | Leading comments in two eval inputs | Nit | Fixed |

## Roster gap matrix

All 11 roles: KEEP. rust-domain-api-correctness: EXTEND (C2).
rust-performance-economics: EXTEND (C5 ownership only). No ADD.

Frequency evidence: none found for any candidate in `ROADMAP.md`, `CHANGELOG.md`, or
`docs/`. Issues were not readable.

| Candidate | Frequency evidence | Severity | Current coverage | Unique decision | Oracle | Cheapest alternative | Expected review cost | Disposition |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Transaction integrity | None found | High (money) | Domain, async | Not separate from domain | Not distinct | Reference plus fixtures instead of a role | unknown | EXTEND domain |
| Persisted format evolution | None found | unknown | Ops, domain | None beyond them | Not distinct | Added OPS-DEF-03 | unknown | KEEP |
| Build productivity | None found | unknown | Build-release, perf (unclaimed) | Ownership gap only | Routing cases 022 to 024 | Claim in perf agent | unknown | EXTEND perf ownership; topic DEFER |
| Native library or plugin | None found | unknown | unsafe-ffi | dlclose and unloading gap | Not defined | Keep unsafe-ffi | unknown | KEEP; gap DEFER |
| Embedded or `no_std` | None found | unknown | None; README defers; routing returns no route | unknown | Not defined | None | unknown | DEFER |
| Wasm | None found | unknown | None; routing returns no route | unknown | Not defined | None | unknown | DEFER |
| Data pipeline overload | None found | unknown | Async, ops | Partial ordering and backlog | Not defined | Keep async and ops | unknown | KEEP; gap DEFER |
| SDK compatibility | None found | unknown | Domain, build | Downstream consumer fixtures | Not defined | Keep domain and build | unknown | KEEP; fixtures DEFER |
