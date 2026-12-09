# Optimization admission

## 1. Failure this addresses

An engineer replaces safe indexing with `get_unchecked` in a "hot loop" because bounds
checks are "slow". Another swaps the global allocator after reading a blog post. A third
proposes SIMD or a lock-free queue. None of them profiled the service. The changes ship. One
introduces undefined behaviour on an input nobody tested, one moves memory use in a direction
nobody measured, and all of them add code that the next maintainer must understand, review,
and keep sound. No business metric moved.

Decision supported: **is this specific optimization admissible: is there evidence of a
bottleneck, a measured benefit, preserved semantics, intact guardrails, and a maintenance
cost the owner accepts?**

## 2. Applicability

- Proposed changes made for speed, memory, or cost: unchecked indexing and other unsafe
  shortcuts, custom or swapped allocators, SIMD, lock-free structures, data-layout changes,
  Cargo profile tuning (LTO, `codegen-units`, `opt-level`), and component rewrites for speed.
- Soundness of any unsafe change is decided by `rust-unsafe-ffi-soundness-agent`. This
  reference decides whether the change is worth having at all.
- Measurement method is in `benchmark-evidence-protocol.md`.

## 3. Invariant

An optimization is admitted only when every gate holds:

| Gate | Evidence required |
|---|---|
| Bottleneck | A profile of a representative workload shows the targeted code accounts for a material share of the cost being reduced |
| Benefit | A controlled before/after comparison with variance shows improvement in the owner's metric |
| Equivalence | The same functional tests pass on the measured build and profile; for unsafe code, a soundness review |
| Guardrails | Error rate, tail latency, and memory do not regress against the service objective |
| Maintenance | The added complexity, review burden, and reversibility are stated and accepted by the owner |

## 4. Decision procedure

1. **Ask for the profile first.** Without one, the answer is "not admitted; profile first". Do
   not debate the technique.
2. **Try the safe, local alternatives** the profile suggests: a better algorithm or data
   structure, fewer allocations, batching, or a different iterator form. These are design
   judgments. Whether the compiler removes a specific bounds check is not established by any
   source here, so only measurement settles it.
3. **Check the semantics of the proposed change.** `slice::get_unchecked` with an out-of-bounds
   index is undefined behaviour even if the result is never used [RS-PRF-E09]. The safe version
   panics on the same input. Swapping a panic for UB is a semantic change, not a speed-up.
4. **Check soundness ownership.** Unsafe code must be sound for any safe caller, and that is the
   author's responsibility [RS-PRF-E10]. A function that is fast only when callers pass valid
   indices must either be `unsafe fn` with a documented contract or validate internally. Route
   the decision to `rust-unsafe-ffi-soundness-agent`.
5. **Check profile and feature tuning as tradeoffs.** Cargo documents optimization level and LTO
   as tradeoffs (faster code against longer compile or link time), warns that results can be
   surprising, and recommends experimenting with levels [RS-PRF-E04]. Validate each choice by
   benchmarking (design judgment). Profile settings take effect only in the workspace-root
   manifest [RS-PRF-E06], so tuning inside a library crate has no effect for its consumers.
6. **Run equivalence on the measured profile.** Release disables overflow checks and debug
   assertions by default [RS-PRF-E05]. Equivalence tests run only under the dev/test profile do
   not exercise the arithmetic that ships.
7. **Price it.** Benefit per successful operation (see `benchmark-evidence-protocol.md`) against
   added review, maintenance, and risk. Report both sides as estimates with inputs.

## 5. Defective case

```rust
// PR: "perf: remove bounds checks in score()"
pub fn score(weights: &[f32], idx: &[usize]) -> f32 {
    let mut total = 0.0;
    for &i in idx {
        // SAFETY: indices come from our own tokenizer
        total += unsafe { *weights.get_unchecked(i) };
    }
    total
}
```

PR description: "Bounds checks are expensive. Criterion shows `score` 18% faster (illustrative
figure)." No profile of the service is attached. The benchmark function feeds constant inputs
without `black_box`.

Analysis:

1. **No bottleneck evidence.** Nothing shows `score` matters to request cost. An 18% gain on
   a function that is a tiny share of request time is negligible at the service level.
2. **Benchmark mechanics.** Constant inputs without `black_box` let the compiler specialise or
   remove work. `black_box` is the documented best-effort guard for benchmarks [RS-PRF-E08].
   The figure may be an artefact.
3. **Semantics.** With safe indexing, a bad index panics. With `get_unchecked`, it is UB even
   though the reference is only read once [RS-PRF-E09].
4. **Unsound public API.** `score` is a safe `pub fn`. Any safe caller can pass an
   out-of-range index and trigger UB, so the function is unsound [RS-PRF-E10]. The `SAFETY`
   comment describes one caller, not the contract.
5. **Maintenance.** Every future change to the tokenizer now carries a memory-safety
   obligation that no test enforces.

## 6. Corrected approach

- Not admitted. Ask for a service-level profile on a representative workload.
- If `score` is shown to be the bottleneck, measure safe alternatives first (design judgment;
  each must be measured): validate `idx` once against `weights.len()` at the tokenizer
  boundary, or restructure so indices come from an iterator over `weights`.
- If unsafe is still proposed after that, it needs measured benefit, an equivalence test on
  the release profile, and a soundness review. The function becomes
  `unsafe fn score_unchecked` with a documented precondition, and a safe wrapper validates once.
  Hand the soundness review to `rust-unsafe-ffi-soundness-agent` and the evidence question to
  `rust-verification-agent`.

Why the naive fix ("add a `debug_assert!(i < weights.len())`") is not enough: debug
assertions are off in the default release profile [RS-PRF-E05]. The check vanishes exactly
where the UB would happen.

## 7. Validation steps and expected behaviour

Nothing has been run. These are runs for the change owner.

| Property | Test or command | Expected |
|---|---|---|
| Bottleneck exists | Sampling profile of the service under a representative load | `score` is a material share of CPU on the request path, or the PR is closed |
| Benefit holds | Before/after per `benchmark-evidence-protocol.md`, inputs through `black_box` | Improvement larger than run-to-run spread, on the release profile |
| Equivalence | Functional tests plus out-of-range index cases, run with `--release` | Safe wrapper returns the defined error; never reaches the unchecked path |
| Guardrails | Service p99, error rate, memory under load | No regression against the objective |

## 8. Valid and ambiguous cases

- **Valid:** setting `codegen-units = 1` and `lto = "fat"` in the binary's root profile after a
  controlled release-build comparison showed a CPU reduction on a representative workload. The
  owner accepted the longer build time. It is a documented tradeoff [RS-PRF-E04], and the setting
  sits where Cargo reads it [RS-PRF-E06]. Hand the CI build-time cost to `rust-build-release-agent`.
- **Valid:** replacing a per-request `Vec` allocation with reuse after a profile showed
  allocator time dominating. The change is safe, local, and measured.
- **Ambiguous:** a swapped global allocator lowers p99 in one workload but raises resident
  memory. Whether that is a win depends on which constraint binds (memory limit or latency
  objective). Report both measurements and ask the owner which objective governs.
- **Ambiguous:** a lock-free queue with a measured throughput gain. Admission waits on a
  soundness and verification review, which Loom or model checking can support but never prove.
  Route it to `rust-unsafe-ffi-soundness-agent` and `rust-verification-agent`.

## 9. Recovery implications

- Unsafe optimizations that shipped without review need a soundness audit before they can be
  kept. Reverting to the safe version is usually the cheapest recovery, and it restores a
  defined panic in place of UB.
- Keep each optimization behind a small, reversible change, such as a feature, a function
  boundary, or a profile setting, so that a regression can be backed out without unwinding
  unrelated work.

## 10. Sources and evidence limits

- `get_unchecked` out of bounds is UB even if the result is unused: [RS-PRF-E09]. Soundness is
  the unsafe author's responsibility: [RS-PRF-E10].
- Optimization level, LTO and codegen units are documented tradeoffs, and Cargo recommends
  experimenting with optimization levels: [RS-PRF-E04]. Release profile defaults, including disabled debug assertions and overflow checks: [RS-PRF-E05].
  Root-only profiles: [RS-PRF-E06]. `black_box` is best-effort: [RS-PRF-E08].
- No source here establishes which bounds checks the compiler removes, the performance of any
  allocator, SIMD, or lock-free structure, or the speed-up of any profile setting for a given
  program. Those are measurements for the owner.
