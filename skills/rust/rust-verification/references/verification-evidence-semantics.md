# Verification evidence semantics

## 1. Failure this addresses

A pull request says "verified with Kani", "Miri clean", or "Loom passes", and reviewers read
that as proof. Then the defect ships. The harness had assumed away the failing inputs, Miri
ran one schedule and skipped the FFI path, or Loom never saw the atomics because the code used
`std` types. The tool ran correctly. The claim made from it was larger than the evidence.

Decision supported: **for each tool result, which of the five statuses does it support
(passed, failed, not run, unsupported, inconclusive), and what is the largest claim that may
be written from it?**

## 2. Applicability

- Miri (rustup nightly component), Loom (documented at 0.7.3), and Kani. Miri and Kani
  documentation was read unpinned. Behaviour of the versions the project runs is **unknown**
  until checked against their own docs.
- This agent never runs these tools. It specifies the command for the change owner and
  interprets supplied output, labelled as the user's measured result.
- Whether a given unsafe abstraction is sound is decided by `rust-unsafe-ffi-soundness-agent`.
  This reference governs only what the tool output contributes to that decision.

## 3. Invariant

Every result is recorded with its tool, version, toolchain, target, command and flags,
assumptions, bounds, seed or schedule budget, and the code under test. It is mapped to one
status and never upgraded:

| Tool outcome | Status | Largest allowed claim |
| --- | --- | --- |
| Miri: no UB reported | passed | No UB detected in these executions on this target [RS-VER-E01] |
| Miri: UB reported | failed | A concrete UB witness; reproduce and minimise |
| Miri: aborts on unsupported FFI or platform API | unsupported | Nothing about that path [RS-VER-E01] |
| Loom: model completes | passed | No failure in the explored interleavings of code using Loom types, within the bound [RS-VER-E03] |
| Kani check SUCCESS with all covers SATISFIED | passed | Property holds for all inputs admitted by the harness assumptions |
| Kani check SUCCESS or UNREACHABLE with a cover UNREACHABLE or UNSATISFIABLE | inconclusive | Possibly vacuous; no claim [RS-VER-E04] [RS-VER-E05] |
| Kani UNDETERMINED | inconclusive | Kani could not conclude [RS-VER-E04] |
| Command never executed | not run | None |

## 4. Decision procedure

1. **Obtain the raw output.** A summary line in a PR description is not evidence. Ask for the
   command, flags, environment variables, toolchain, and full output.
2. **Identify the code actually checked.** Miri: the tests that ran, excluding FFI
   paths [RS-VER-E01]. Loom: only code that uses Loom's replacement types [RS-VER-E03]. Kani:
   only the harness's entry point, over the inputs `kani::any()` produces [RS-VER-E07] and that
   survive every `kani::assume` [RS-VER-E06].
3. **Check vacuity.** For each Kani harness, require at least one `kani::cover!` that
   witnesses the precondition of the property being reachable. A SUCCESS without a SATISFIED
   cover is at most inconclusive [RS-VER-E04] [RS-VER-E05].
4. **Read every assumption as a scope limit.** Each `kani::assume` removes inputs. Ask whether
   attacker-controlled or malformed inputs were removed. If so, the claim does not cover them.
5. **Record bounds.** Loom preemption bounds [RS-VER-E03]; Miri seeds tried [RS-VER-E02]. For
   Kani, the retrieved usage page documents only that `--default-unwind` sets a default global
   upper loop-unwinding bound for proof harnesses [RS-VER-E12]. How an insufficient bound is
   reported is **not described** in the pages this skill verified. Record every bound flag used,
   and make no claim beyond that.
6. **Map to a status** with the table in section 3, and write the claim with its scope.

## 5. Defective case

Adversarial scenario: **model checker succeeds vacuously.**

```rust
#[kani::proof]
fn rejects_truncated_frames() {
    let buf: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= buf.len());
    kani::assume(len >= HEADER_LEN);                          // added after a FAILURE
    let declared = u16::from_be_bytes([buf[2], buf[3]]) as usize;
    kani::assume(declared <= len - HEADER_LEN);               // "inputs are well formed"
    if let Err(e) = parse_frame(&buf[..len]) {
        assert!(matches!(e, FrameError::Truncated));          // the property under test
    }
}
```

PR text: "parse_frame verified by Kani, all checks SUCCESS."

Analysis:

- **The property's precondition was assumed away.** Truncation means fewer bytes than the
  header declares. The two added assumptions exclude exactly those inputs. If `parse_frame`
  never returns `Err` for the remaining inputs, the assertion is unreachable. Kani then
  reports it as UNREACHABLE or SUCCESS, which holds only vacuously [RS-VER-E04].
- **An assumption was added to silence a FAILURE.** That FAILURE was a counterexample, and
  probably the defect. Weakening a harness to reach green is the same as weakening an
  assertion.
- **No cover statement exists**, so nothing in the output shows the `Err` branch was ever
  reachable [RS-VER-E05].
- **Correct status:** inconclusive. The PR claim must be withdrawn, not rephrased.

## 6. Corrected approach

```rust
#[kani::proof]
fn rejects_truncated_frames() {
    let buf: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= buf.len());                 // only the slice-bounds precondition
    let input = &buf[..len];
    // Truncated: shorter than the header, or fewer payload bytes than the header declares.
    // `||` short-circuits, so `len - HEADER_LEN` is evaluated only when it cannot underflow.
    let truncated = len < HEADER_LEN
        || (u16::from_be_bytes([buf[2], buf[3]]) as usize) > len - HEADER_LEN;
    kani::cover!(len < HEADER_LEN, "short buffer shape");                 // input shape only
    kani::cover!(truncated && len >= HEADER_LEN, "declared length too big"); // input shape only
    let result = parse_frame(input);
    if truncated {
        // In-branch cover: a truncated input actually reaches the assertion below.
        kani::cover!(result.is_err(), "truncated input rejected");
        // The property itself: every truncated input is rejected.
        assert!(matches!(result, Err(FrameError::Truncated | FrameError::TooShort)));
    } else if let Ok(f) = result {
        // Weak bound only; assert equality with the declared length only if the
        // documented frame contract says the payload is exactly that long.
        kani::cover!(true, "non-truncated Ok path reachable");
        assert!(f.payload.len() <= len - HEADER_LEN);
    }
}
```

What changed and why:

- The only assumption left is the one the API itself requires. Malformed inputs are back in
  scope.
- The property is asserted directly: whenever the input is truncated, `parse_frame` must return
  `Err`. A parser that ignores the declared length and returns `Ok` on a truncated input now
  produces a FAILURE with a counterexample, instead of a SUCCESS.
- The first two covers sit before `parse_frame` and show only that those input shapes can be
  built. The covers inside each branch sit where the assertions are: a cover SATISFIED together
  with that assertion's check reported SUCCESS (not UNREACHABLE) shows at least one input reaches
  the assertion, which rules out total vacuity. It does not rule out `assume` or stubs pruning
  some inputs, which stays a review item. A check reporting FAILURE is a failure whatever the
  covers report. Otherwise, if any cover is UNSATISFIABLE or UNREACHABLE, the result is
  inconclusive and the harness needs review before any claim [RS-VER-E04] [RS-VER-E05].
- `HEADER_LEN` (at least 4, so the declared length sits inside the header) and the frame contract
  come from the code under review. The non-truncated assertion is deliberately weak until that
  contract is stated.
- The original FAILURE counterexample becomes a regression unit test. Fix the defect in
  `parse_frame` with `rust-domain-api-correctness-agent` if the expected error contract is
  unclear.

## 7. Validation steps and expected behaviour

Nothing below was run by this agent. The change owner runs each in a trusted environment and
reports it as passed, failed, not run, unsupported, or inconclusive.

| Property | Test/command | Expected |
| --- | --- | --- |
| Harness is not vacuous | `cargo kani --harness rejects_truncated_frames` [RS-VER-E12] | Every cover SATISFIED; checks SUCCESS, or FAILURE with a counterexample to fix |
| Regression captured | Unit test built from the former counterexample | Fails before the fix, passes after |
| UB on tested paths | `cargo +nightly miri test`, repeated with several `-Zmiri-seed` values | No UB reported; record the seeds. Not a soundness proof [RS-VER-E01] [RS-VER-E02] |
| Concurrency primitive | Loom model over the primitive, built with Loom types | Completes within the stated preemption bound; record the bound [RS-VER-E03] |

## 8. Valid and ambiguous cases

- **Valid:** `kani::assume(len <= buf.len())` alone. It restates a precondition the API enforces
  by construction, so it removes no reachable production input.
- **Valid:** a Miri run that reports "unsupported" on an FFI call, recorded as unsupported with
  the FFI path routed to another kind of evidence (an integration test on the real target).
- **Ambiguous:** an assumption that mirrors validation done by a caller in another crate.
  Whether every production caller validates first is a repository question. Record the claim
  as conditional on that caller contract until it is shown.

## 9. Recovery implications

When a published "verified" claim turns out vacuous, downgrade it in the record to
inconclusive, and re-open any risk decision that relied on it. Defects that escaped while the
claim stood need a reproduction and a check of what data they touched. That is a decision for
the domain owner, not something a new harness repairs.

## 10. Sources and evidence limits

- Miri scope, limits, and seeds: [RS-VER-E01] [RS-VER-E02]. Loom scope and bounds: [RS-VER-E03].
- Kani statuses, vacuity, and covers: [RS-VER-E04] [RS-VER-E05]. `kani::assume` and
  `kani::any`: [RS-VER-E06] [RS-VER-E07].
- `cargo kani --harness` and the `--default-unwind` bound flag: [RS-VER-E12].
- No source here establishes how Kani reports an insufficient unwinding bound, Kani's exact
  output text, or the behaviour of a specific Miri or Kani release. Treat them as unknown until
  supplied.
