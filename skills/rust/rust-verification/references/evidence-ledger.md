# Evidence ledger — rust-verification

Every material upstream claim in this skill cites one row below as `[RS-VER-Exx]`.
`tests/validate-skill-references.py` fails the build if a citation has no row, a row is never
cited, or a source is not an allow-listed host. `VERIFIED` means the section was retrieved on
the retrieval date and supports the claim as worded. It is documentation verification, not a
behavioural test of any tool. Miri, Kani, and Loom rows describe the tools' own documented
semantics at the retrieval date (Loom 0.7.3; Miri and Kani unpinned). Re-check them against the
tool versions the project actually runs. The retrieved Kani usage page documents only that
`--default-unwind` sets a default global upper loop-unwinding bound for proof harnesses; how an
insufficient bound is reported is not stated in the retrieved pages, so this skill makes no claim
about it.

| ID | Claim | Source | Section | Retrieved | Status |
| --- | --- | --- | --- | --- | --- |
| RS-VER-E01 | Miri reports whether a particular execution such as a test suite causes UB, tests one of many possible executions, does not catch every violation, cannot ensure soundness, and has no access to most platform-specific APIs or FFI | <https://github.com/rust-lang/miri> | README | 2026-12-08 | VERIFIED |
| RS-VER-E02 | Running Miri with different -Zmiri-seed values alleviates its single-execution limitation to some extent, and its weak memory emulation is not complete, so some legal behaviours are never produced | <https://github.com/rust-lang/miri> | README | 2026-12-08 | VERIFIED |
| RS-VER-E03 | Loom permutes concurrent executions under the C11 memory model, sees only code using its types, cannot model all relaxed-ordering interleavings, is boundable by preemptions, and limits thread count | <https://docs.rs/loom/latest/loom/> | Crate overview; Implementation; Limitations and Caveats; MAX_THREADS constant (loom 0.7.3) | 2026-12-09 | VERIFIED |
| RS-VER-E04 | A Kani check reports SUCCESS, FAILURE, UNREACHABLE, or UNDETERMINED; SUCCESS can hold vacuously when the harness is over-constrained, UNREACHABLE means the property holds vacuously, and UNDETERMINED means Kani could not conclude | <https://model-checking.github.io/kani/verification-results.html> | Check results | 2026-12-08 | VERIFIED |
| RS-VER-E05 | A kani::cover! property reports SATISFIED, UNSATISFIABLE, UNREACHABLE, or UNDETERMINED, and an unreachable or unsatisfiable cover property may indicate an incomplete proof | <https://model-checking.github.io/kani/verification-results.html> | Cover property results | 2026-12-08 | VERIFIED |
| RS-VER-E06 | Kani proof harnesses set up preconditions with kani::assume() | <https://model-checking.github.io/kani/tutorial-first-steps.html> | Summary | 2026-12-08 | VERIFIED |
| RS-VER-E07 | kani::any() creates nondeterministic symbolic values and is implemented only for types whose type invariants are enforced | <https://model-checking.github.io/kani/tutorial-nondeterministic-variables.html> | Nondeterministic variables | 2026-12-08 | VERIFIED |
| RS-VER-E08 | Features enabled on a dependency used by multiple packages are unified (with resolver-2 exceptions for build-dependencies, proc-macros, non-built target platforms, and dev-dependencies), covering every feature combination needs exponentially many configurations, and tests, docs, and Clippy run only the default feature set by default | <https://doc.rust-lang.org/cargo/reference/features.html> | Feature unification; Feature resolver version 2; Feature combinations | 2026-12-09 | VERIFIED |
| RS-VER-E09 | Ignored tests are compiled in test mode but not executed, and the test harness supports --include-ignored to force them to run | <https://doc.rust-lang.org/reference/attributes/testing.html> | The ignore attribute | 2026-12-08 | VERIFIED |
| RS-VER-E10 | A should_panic test passes only if the function panics, and with the expected key the given string must appear in the panic message | <https://doc.rust-lang.org/reference/attributes/testing.html> | The should_panic attribute | 2026-12-08 | VERIFIED |
| RS-VER-E11 | Tests returning unit pass if they terminate without panicking, tests returning Result pass on Ok, and tests that do not terminate neither pass nor fail | <https://doc.rust-lang.org/reference/attributes/testing.html> | The test attribute | 2026-12-08 | VERIFIED |
| RS-VER-E12 | cargo kani works like cargo test but analyzes all proof harnesses by default, the --harness option checks a single harness, and --default-unwind sets a default global upper loop-unwinding bound for proof harnesses | <https://model-checking.github.io/kani/usage.html> | Usage; Common command line flags | 2026-12-08 | VERIFIED |
