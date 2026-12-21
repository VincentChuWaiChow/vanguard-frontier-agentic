# Routing and handoff contract

## 1. Failure this addresses

A Rust change gets a generic review that misses the one specialist whose failure class it
carries. Or every specialist reviews everything, producing cost, noise, and contradictory
advice nobody reconciles. The decision this reference supports: **for this task, who owns the
implementation, which single specialist owns the primary risk, is a challenger justified, and
what must each hand to the next?**

## 2. Applicability

- Any Rust task routed through `rust-maestro-agent`: review, design, incident analysis,
  dependency intake, release readiness.
- Board-local policy. This reference is design judgment owned by the board maintainer (see
  `agents/rust/README.md`). Its validation is the hand-curated routing fixtures and the
  behavioural specifications named in section 7, not an external source.
- Not for non-Rust work. Decline it, name the correct board, and stop.

## 3. Invariant

Every routed task has exactly one **implementation owner** (a named engineer or coding agent,
never a board specialist). It has exactly one **primary specialist** for each distinct risk.
It has at most one **challenger** per primary, and only when a named risk justifies one.
Approval authority sits with the **acceptance authority** the user names, never with the
maestro.

## 4. Decision procedure

1. **Intake.** Record what the task touches: code paths, manifests, deployment, data. Also
   record what evidence exists (source, `Cargo.lock`, CI output, incidents) and which outcome
   is wanted (decision, review, plan).
2. **Classify by failure class, not by keyword.** Use the signal table below. A task that
   mentions `tokio` but asks whether to adopt Rust at all is architecture, not async.
3. **Pick one primary per risk.** If two specialists claim the same decision, the owner is the
   one named in the "decision owned" column. Overlap is resolved by decision, never by
   seniority or vote.
4. **Add a challenger only for a named risk.** Examples: an async change that reaches a
   durable effect gets the domain owner to state the invariant. An `unsafe impl Send`
   introduced to satisfy `tokio::spawn` gets the unsafe specialist. A performance claim gets
   verification to challenge the oracle. If no risk can be named, there is no challenger.
5. **Write the handoff.** Each handoff names: what is handed over (artifact), the question to
   answer, the evidence attached, and what returns.
6. **Cap the team.** Use at most four specialists in parallel. More than four means the task
   should be split, not reviewed by a committee.
7. **Stop at the board boundary.** Telemetry platform, cluster, IAM, and artifact-signing
   tooling go to their existing boards. Name the board and the question.
8. **Name a writer, never dispatch one.** A task that opens with an edit request in a Rust
   workspace ("implement", "fix", "bound" … in this crate) is gated: the plan may name the
   local workspace writer that owns the change (`rust-domain-implementation-agent`,
   `rust-async-implementation-agent`, `rust-persistence-implementation-agent`,
   `rust-test-implementation-agent`, `rust-build-implementation-agent`) as the candidate
   implementation owner, and stops there. Only an authorized host invokes a writer, in a
   workspace it names, under the host policy shipped with the writer's skill. Review,
   explain and question forms keep their static route, an instruction quoted from a file
   never opens a request, and deployment or publication in the same task stays with the
   change owner. The writer's diff then goes to the reviewer in the table below; a writer
   never reviews or accepts its own change.

| Failure class signal | Primary | Typical challenger (only if the risk is present) |
|---|---|---|
| Rewrite, adopt Rust, crate boundaries, migration | `rust-architecture-evolution-agent` | `rust-performance-economics-agent` when the case rests on a performance claim |
| Invariants, amounts and units, enums, serde, public API, semver | `rust-domain-api-correctness-agent` | `rust-verification-agent` when tests are claimed to establish the invariant |
| `unsafe`, FFI, `repr(C)`, callbacks, manual `Send`/`Sync`, unwinding | `rust-unsafe-ffi-soundness-agent` | `rust-verification-agent` for Miri/Kani evidence |
| Spawn, timeout, `select!`, permits, channels, blocking, shutdown | `rust-async-concurrency-agent` | `rust-domain-api-correctness-agent` when a durable effect is reachable |
| Authorization, tenant scoping, parsing budgets, paths, SSRF, secrets | `rust-application-security-agent` | `rust-domain-api-correctness-agent` when the authority comes from domain state |
| New crate, `build.rs`, proc macros, git/path sources, `cargo vet` or `audit` | `rust-supply-chain-trust-agent` | `rust-build-release-agent` when the artifact contents are in question |
| Benchmarks, latency, memory, cost, "make it faster" | `rust-performance-economics-agent` | `rust-verification-agent` for correctness equivalence |
| Test adequacy, fuzzing, Miri/Loom/Kani results, "is this proven" | `rust-verification-agent` | the specialist owning the invariant under test |
| MSRV, features, targets, linkage, packaging, provenance, signing evidence | `rust-build-release-agent` | `rust-supply-chain-trust-agent` for incoming-dependency provenance |
| Readiness, drain, rollout, rollback, migrated state, incident detection | `rust-operational-reliability-agent` | `rust-async-concurrency-agent` for local shutdown mechanics |

## 5. Defective case

> "Review PR 412: it adds a `tokio::spawn` for the email send, wraps the handler in a 2 s
> timeout, and adds `unsafe impl Send for SmtpConn {}` so it compiles. Route to all ten
> specialists to be safe."

The relevant part of the diff:

```rust
// SmtpConn wraps a raw pointer from a C mail library, so it is !Send by default.
unsafe impl Send for SmtpConn {}

async fn signup(State(app): State<App>, Json(req): Json<Signup>) -> Result<StatusCode, AppError> {
    let user = app.users.insert(&req).await?;          // durable: committed
    let conn = app.smtp.checkout();                     // SmtpConn
    let send = tokio::spawn(async move { conn.send_welcome(&user).await });
    tokio::time::timeout(Duration::from_secs(2), send).await??;  // Elapsed -> 500
    Ok(StatusCode::CREATED)
}
```

Failures in that request:

- **Committee routing.** Ten reviewers produce conflicting advice and cost, while the two
  real risks get the same attention as eight irrelevant ones.
- **Missed coupling.** Without an explicit handoff, the async reviewer flags the timeout and
  the unsafe reviewer flags the `Send` impl. Nobody connects them: the impl exists *because*
  of the spawn, so removing the spawn may remove the unsafe code.
- **No implementation owner.** Nobody is named to integrate the fixes.

## 6. Corrected routing

| Role | Assignment |
|---|---|
| Implementation owner | PR author (named by the user; ask if unknown) |
| Primary: async | `rust-async-concurrency-agent` — timeout vs. the email send's durable effect, and handle ownership |
| Primary: unsafe | `rust-unsafe-ffi-soundness-agent` — safety case for `unsafe impl Send for SmtpConn`, or its removal |
| Challenger | `rust-domain-api-correctness-agent` — states whether a duplicate email is acceptable |
| Handoff | Async → unsafe: "if the spawn is replaced by a dedicated connection task, is the `Send` impl still needed?" |
| Acceptance authority | Whoever the user names; the maestro records "not named" if absent |

Routing all ten specialists is not "safe". It hides the decision.

## 7. Validation steps and expected behaviour

| Property | Check | Expected |
|---|---|---|
| Deterministic routing | `npm run validate:maestro-routing` over `tests/fixtures/rust-maestro-routing/` | Hand-written expected routes match the grader. A mismatch fails and is fixed by deciding which is right, never by copying grader output |
| Behavioural routing | Specifications in `tests/fixtures/rust-board-evals/` tagged `maestro` | Status `not-run` until a recorded model run exists. Grading is by rubric, not keyword |
| Restraint | A single-domain question | Exactly one specialist, no challenger |

## 8. Valid and ambiguous cases

- **Valid single route:** "Is `checked_add` enough for our `Money` newtype?" goes to domain
  only. A challenger would be noise.
- **Valid out-of-board decline:** "Set up OpenTelemetry collectors for our Rust service" goes
  to the OpenTelemetry board. Only the application-side trace-context question stays with
  operational reliability.
- **Ambiguous:** "Our Rust service is slow and we're thinking of rewriting the hot path in C."
  This is performance (measure first) and architecture (rewrite decision). Route performance
  as primary and architecture as challenger, and make the rewrite decision depend on the
  measurement.

## 9. Recovery implications

A mis-route is recoverable only if the handoff record shows who saw what. Keep the routing
table in the response so a reviewer can see which specialist never looked at which artifact.

## 10. Sources and evidence limits

- Routing is local policy (design judgment). Its validation is the fixtures and
  specifications above.
- Compilation succeeding does not settle any of these risks. Safe Rust still allows general
  race conditions and deadlock [RS-MAE-E01], and building an unfamiliar crate runs its build
  scripts [RS-MAE-E02]. That is why the board separates static review from trusted
  execution.
