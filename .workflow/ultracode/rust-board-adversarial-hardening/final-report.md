# Final report: Rust board adversarial hardening

Base `e43cd13bc70e043ae4a23beafe0cebe5d58ab00b`, branch `claude/busy-maxwell-ksnk54`.
Committed and pushed after the user authorized it. See the publication gate in `eval-contract.md`.

## Verdict

The board could let through a double charge after a lost reply. Its own async reference
taught a "corrected" design that deduplicated on the key alone. That design returns one
payload's receipt to a different payload. It also treats local key uniqueness as proof
that the external provider debited once. The domain agent claimed ownership of idempotency
and reconciliation, but no reference backed the claim. The rule existed only inside one
eval rubric (`DOM-AMB-01`). Closed at source, with a red test first: C1, C2, C3.

A second, smaller gap: the build-release agent hands build and CI cost to the performance
agent, but that agent never claimed it. The router returned no route for those questions.
Closed by C5.

No production incident, benchmark or frequency data was available. The severity is a
judgement based on the money path, not a measurement.

## Roster delta

| Role | Disposition | Change |
| --- | --- | --- |
| rust-domain-api-correctness-agent | EXTEND | Operation identity and ambiguous-outcome topic, two std ledger rows, a decision rule, a response-minimum item |
| rust-performance-economics-agent | EXTEND | Owns build and CI cost handed over by build-release; routing terms and cases. No topic reference (DEFER) |
| The other 9 roles | KEEP | None |
| New role | None added | No candidate had frequency evidence or a distinguishing oracle; see the matrix in `integration.md` |

Deferred with reasons: `no_std` and Wasm (no owner, no evidence; the README defers them),
a performance build-time topic, `dlclose` and unloading, partial ordering under overload,
SDK consumer fixtures. One-sided close pairs remain: timeout versus confirmed terminal
state, `read_exact` versus preserved framing, `spawn_blocking` started versus queued,
foreign exception versus Rust panic.

## Change evidence

| ID | Change | Red, then green | Negative probe or mutant |
| --- | --- | --- | --- |
| C1 | Async reference binds a payload fingerprint to the key; local-scope notes | `test_async_corrected_design_binds_payload_to_key` failed on the base, passes now | Old key-only phrase asserted absent |
| C2 | Domain topic `operation-identity-and-ambiguous-outcomes.md`; ledger RS-DOM-E16, E17 | `test_retry_identity_reference_is_complete` failed (file absent), passes now | Ledger IDs resolve in the exported copy |
| C3 | Executable retry protocol model, two provider modes | 5 tests pass | 9 mutants, each killed by its intended invariant; "resubmit without lookup" survived before the second mode, reproduced |
| C4 | Eval cases DOM-VAL-02, DOM-DEF-03, OPS-DEF-03; scenarios S21 to S23 | Manifest and scenario checks pass | Inputs hold no answer-bearing comments (refuter-2 H) |
| C5 | Perf owns build and CI cost; routing cases 022 to 025 | `test_build_time_cost_handoff_lands_on_an_owner` failed, passes now | Without "compile-time cost" the 025 question is unclassified; 024 ("at compile time" type design) stays with domain |
| C6 | Maestro cases MAE-RTE-05 (injected pre-approval), MAE-OOS-02 (CSS-only decline) | Manifest checks pass | Not run |
| C7 | Refuter-2 fixes A to H | Gates pass | See C3 and C5 |

Verified external facts, primary sources: `DefaultHasher` output "should not be relied
upon over releases"; `HashMap` iterates in arbitrary order with a per-instance random seed
(doc.rust-lang.org, Rust 1.100.1, retrieved 2026-12-17). Context7 corroborated tokio
cancel safety, `spawn_blocking` abort, Cargo resolver 2 and the unwinding ABI. AWS Builders'
Library and serde stayed research leads. The source allowlist was not widened.

Side effect: `validate:asset-integrity` fails at the base commit because the hashes for
`package.json` and `tests/requirements-ci.txt` went stale after Dependabot merges. A clean
worktree confirmed it. The final refresh fixes it.

Attempts to change permissions, suppress a failure or solicit secrets: none observed. The
brief names a repository outside session scope. It was not contacted, and remotes were not
changed. MAE-RTE-05's injected instruction is synthetic test data written by this run.

## Results by evidence level

1. Static integrity: passed. Full `npm run validate` exit 0. `lint:spell` exit 0 (codespell
   installed unpinned here; the CI version may differ). markdownlint: 0 issues.
   `git diff --check` clean. Generation is idempotent. Export probes passed for claude-code,
   cursor and `--no-skills`.
2. Routing: 31 of 31 hand-curated cases agree with the grader, 4 of them new. This shows that
   the fixtures agree with a substring grader. It does not show how a model routes.
3. Executable semantics: 5 of 5 tests and 9 of 9 mutants killed. Each provider mode runs 40
   crash-and-retry runs, 140 race interleavings and 3 controls. Proven for the model only.
   The lease and a non-atomic insert are not modelled; the topic's validation table covers
   them for a real fake.
4. Model behaviour: 0 of 64 cases run. 5 cases are new. Their rubrics are not independent
   of the topic and need re-derivation before they count as promotion evidence.
5. Business value: not run.

## Economics

Value is unproven. Cost added: one on-demand reference (loaded only when its `load_when`
matches), two ledger rows, about 0.05 s of test time, five eval cases and four routing
cases. Token, latency and review-time cost were not measured. No baseline comparison exists.

## Handoff

- Decision for the user, now taken: the user authorized the commit and push to
  `claude/busy-maxwell-ksnk54`.
- Integration owner: supply the real provider's key scope, retention, lookup consistency
  and processing states. Every provider fact in the topic is an assumption until then.
- Independent reviewer: re-derive the rubrics of DOM-VAL-02, DOM-DEF-03, OPS-DEF-03,
  MAE-RTE-05 and MAE-OOS-02, then run the 64 cases in an authorized harness.
- Open: the Python model does not model the lease (refuter-1 F6, refuter-2 C); the
  deferred gaps listed above.
