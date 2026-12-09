# Benchmark evidence protocol

## 1. Failure this addresses

**Benchmark improves while errors increase.** A pull request titled "perf: faster upstream
calls" attaches a load-test summary: throughput up, median latency down. It is approved and
deployed. Customer-visible failures rise, clients retry, and the fleet scales *up*. The
throughput gain was requests failing faster. The summary never showed the error rate, and
every failed request was counted as throughput.

The general failure: performance decisions made on numbers that are unrepresentative,
uncontrolled, single-shot, or measured on code that no longer does the same thing.

Decision supported: **does this evidence support the performance or cost claim for the
production workload, and what does each successful business operation cost before and
after?**

## 2. Applicability

- Any claim that a Rust change is faster, cheaper, or uses less memory: microbenchmarks
  (Criterion, Divan, or the built-in harness), load tests, profiles, and production
  before/after comparisons.
- Benchmarking method is cited from the Rust Performance Book, a community book and not a
  normative specification [RS-PRF-E01]. Profile defaults come from the current Cargo book.
  A project may override any of them, so always read the actual configuration.
- This reference evaluates evidence the user supplies. It never runs a benchmark.

## 3. Invariant

A before/after comparison is a **measured result** only if every row below is recorded for
both sides and differs only where the change itself differs:

| Dimension | Recorded | Why it matters |
|---|---|---|
| Hardware or instance type, CPU governor, co-tenancy | Yes | Different machines produce different numbers |
| Toolchain version, Cargo profile, profile overrides | Yes | Dev and release differ greatly; config and env can override `Cargo.toml` [RS-PRF-E06] |
| Enabled features | Yes | Features are unified per build invocation and can differ between harness and service [RS-PRF-E07] |
| Input distribution and size | Yes | Real-world inputs are best [RS-PRF-E01] |
| Warm or cold (CPU caches, page cache, connection pools) | Yes | Cold-start and steady state are different claims |
| Repetitions, variance, raw data | Yes | Wall time can have high variance [RS-PRF-E02] |
| Latency distribution (p50, p99, max), successful throughput, error rate by class, memory | Yes | Guardrails; throughput counts **successes only** |

## 4. Decision procedure

1. **State the claim as a business metric**: cost per successful operation, tail latency
   against the objective, or peak memory against a limit.
2. **Check representativeness.** Does the workload match production usage and input
   distribution? A microbenchmark is evidence about its own code path. Microbenchmarks are
   useful in moderation, and realistic workloads are what support claims about the
   program [RS-PRF-E01].
3. **Check the build on both sides.** A dev build is the default for `cargo build`, `run` and
   `check`, and is unoptimized (opt-level 0). Release builds omit debug assertions and overflow
   checks by default [RS-PRF-E03]. Compare the profile values actually used. The defaults are
   opt-level 3, `lto = false`, and `codegen-units = 16` for release, and `bench` inherits
   release [RS-PRF-E05].
4. **Check variance.** Require repetitions and raw data. Wall time can vary because of tiny
   memory-layout changes, so a small difference may be noise. Lower-variance metrics such as
   instruction counts can supplement it [RS-PRF-E02].
5. **Check microbenchmark mechanics.** Inputs and outputs should pass through
   `std::hint::black_box` so the compiler cannot optimize the measured code away. It works on
   a best-effort basis and is generally reliable for benchmarking [RS-PRF-E08]. The built-in
   `#[bench]` harness needs nightly [RS-PRF-E11], so record the toolchain.
6. **Read the guardrails before the headline.** Error rate by class, p99 and max latency, and
   memory. If any guardrail regressed against the service objective, the benefit is rejected,
   whatever the headline says.
7. **Compute cost per successful operation** (an **estimate**; every input is explicit):

   ```text
   cost_per_success = (unit_price_per_hour × instance_count)
                      ÷ (successful_ops_per_second × 3600)
   ```

   `unit_price_per_hour` and `instance_count` come from the owner's billing data, never from
   memory. `successful_ops_per_second` excludes every error, timeout, and shed request.

## 5. Defective case

```rust
// before
let upstream = UpstreamClient::new(Config { timeout: Duration::from_secs(2), ..cfg });
// after: "perf: faster upstream calls"
let upstream = UpstreamClient::new(Config { timeout: Duration::from_millis(200), ..cfg });
```

```yaml
# Load-test summary attached to the PR (illustrative figures, not a measurement)
before: { requests_per_sec: 1000, p50_ms: 180, p99_ms: 1900 }
after:  { requests_per_sec: 1600, p50_ms: 90,  p99_ms: 210 }
```

The reviewer asks for the status-code breakdown of the same runs (still illustrative):
before, 0.1% errors; after, 45% errors, nearly all upstream timeouts returned as 504.

Analysis:

1. **Throughput counts failures.** Successful throughput is about 999/s before
   (1000 × 0.999) and 880/s after (1600 × 0.55). The service does *less* useful work.
2. **Latency improved only because work was abandoned.** A request cut off at 200 ms is fast
   and useless. The p99 of *successful* requests was never reported.
3. **Cost per success rose.** On the same fleet, cost per success scales with
   1 ÷ successful throughput, so after/before ≈ 999 ÷ 880 ≈ 1.14, roughly 14% *more* per
   success. That is before counting the extra load from client retries.
4. **Semantics changed.** Requests that used to succeed now fail. That is a behaviour change
   to the service contract, not an optimization.
5. **Configuration missing.** Neither side records hardware, profile, features, or warm/cold
   state, so even the honest part of the comparison is inconclusive.

## 6. Corrected approach

Reject the claimed benefit and report the regression. If the motivation was the 1.9 s p99,
locate its cause first: profile the slow path and check upstream latency. Async mechanics such
as a blocked worker or an unbounded queue go to `rust-async-concurrency-agent`. Any timeout
change is then evaluated as a reliability decision, with successful p99, error budget, and
retry behaviour as guardrails.

Why the naive fix ("add the error rate to the summary") is not enough: the comparison is still
uncontrolled. Require the full record from section 3 on both sides, with raw data, before any
number is called a measured result.

## 7. Validation steps and expected behaviour

Nothing has been run. These are runs for the change owner, in a non-production environment
with synthetic or anonymised inputs.

| Property | Test or command | Expected |
|---|---|---|
| Same build both sides | Record `rustc -V`, the resolved profile, and `cargo tree -e features` for each side | Identical except for the change |
| Successful throughput | Load test reporting status by class | Successes per second, reported separately from errors |
| Guardrails hold | p99 of successful requests, error rate, peak RSS against the objective | No regression beyond the stated tolerance |
| Variance | At least several repetitions per side, alternated, with raw data kept | Spread reported; difference larger than spread, or "inconclusive" |
| Equivalence | The same functional test suite run on the **measured** profile | Passes; see `optimization-admission.md` |

## 8. Valid and ambiguous cases

- **Valid:** a change lowers CPU per request while errors, p99, and memory stay flat across
  repeated, alternated runs on the same release build and workload. Accept it as a measured
  result and price it per successful operation.
- **Valid:** a faster-failing path is the *intended* change. Load shedding returns 503 sooner
  under overload, and the objective counts shed requests separately. Evaluate it as an overload
  policy with `rust-async-concurrency-agent` and `rust-operational-reliability-agent`, not as a
  speed-up.
- **Ambiguous:** instruction counts fall but wall time does not move. Lower-variance metrics
  are an alternative signal [RS-PRF-E02], but users and invoices see time and resources. Report
  "no demonstrated business benefit" unless the owner's metric is CPU time.

## 9. Recovery implications

- If a fail-fast "optimization" is already deployed, rollback restores the timeout. Requests
  that failed in between may need replay or reconciliation, which belongs to the domain owner
  (`rust-domain-api-correctness-agent`).
- Keep the raw before/after data with the decision. Without it, the next regression has no
  baseline.

## 10. Sources and evidence limits

- Workload realism and microbenchmark scope: [RS-PRF-E01]. Wall-time variance and alternative
  metrics: [RS-PRF-E02]. Release versus dev builds: [RS-PRF-E03]. Profile defaults: [RS-PRF-E05].
  Root-only profiles and config overrides: [RS-PRF-E06]. Feature unification per invocation:
  [RS-PRF-E07]. `black_box`: [RS-PRF-E08]. Built-in bench harness needs nightly: [RS-PRF-E11].
- No source here establishes any price, any speed-up for any workload, or a statistical test
  that is "correct" for a given comparison. All figures in this file are illustrative.
