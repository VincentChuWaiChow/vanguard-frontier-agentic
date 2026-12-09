# Adoption decision record

## 1. Failure this addresses

A team proposes rewriting a working component in Rust. The case cites a benchmark another
company published and a general statement that Rust is "memory safe". Nobody has counted
this system's defects, measured its cost, or estimated the parity work. The rewrite starts
and runs for quarters. The old and new implementations diverge, integration shims pile up,
and the defect class or cost that motivated the work was never measured, so nobody can say
whether it improved.

The reverse failure is just as real. A measured, recurring defect class stays in a component
for years because nobody framed a bounded, reversible way to replace it.

Decision supported: **does Rust answer this constraint better than retaining the current
implementation or making a smaller change, and if so, what bounded commitment is being
approved?**

## 2. Applicability

- Any proposal to adopt Rust for a new component, rewrite or port an existing one, or expand
  an existing Rust pilot.
- This reference is about the decision. Boundary mechanics and migration sequencing are in
  `incremental-migration-and-interop.md`. Measuring a performance or cost claim belongs to
  `rust-performance-economics-agent`. Soundness of any unsafe or FFI code belongs to
  `rust-unsafe-ffi-soundness-agent`.
- Most content here is **design judgment**. Ledger rows are cited only where a Rust or Cargo
  fact changes the decision.

## 3. Invariant

An approvable decision record contains all of the following. Missing any one blocks approval
of the Rust option, but not of a measurement plan.

| Element | What must hold |
|---|---|
| Constraint | Stated as a failure of *this* system, with an evidence class |
| Options | Retain current, smallest viable change, Rust option(s), evaluated on the same criteria |
| Scope | Bounded: named component, named interface, named out-of-scope items |
| Success criteria | Measurable against a baseline recorded *before* the change |
| Owner | One accountable person or team for the decision and the pilot |
| Recovery path | Works at every step, not only after completion |
| Abandonment criterion | A condition plus a decision date that stops the work |

## 4. Decision procedure

1. **Classify the motivating evidence.** An external benchmark is evidence about someone
   else's workload. A generic language property is a documented fact about Rust, not about
   this system. Only incident records, defect classifications, or measurements of this system
   count as evidence for *this* constraint. If none exist, the recommendation is "measure
   first", with a named owner.
2. **Check what the language property actually buys.** Safe Rust's memory-safety guarantee
   depends on every unsafe block it relies on being sound for any safe caller. That burden
   falls on the programmer who writes the unsafe code [RS-ARC-E07]. A component that is mostly
   FFI glue or unsafe parsing gets less of the guarantee than one written in safe Rust. Ask what
   fraction of the proposed component would be unsafe.
3. **Write down the retain option honestly.** Include the cost of keeping it (incident rate,
   on-call load, hardening work such as fuzzing or sandboxing the existing code) and what
   would make it fail.
4. **Write down the smallest viable change.** Examples: fuzz and fix the existing parser,
   isolate it in a separate process, add input limits, or replace one function rather than the
   service.
5. **Cost the Rust option.** Include parity work, the period of running two implementations,
   build and toolchain cost, review capacity, and hiring. Cargo compiles and runs build
   scripts before building a package, so the build pipeline gains executable steps that need
   trust and maintenance [RS-ARC-E08]. State each cost as an estimate with inputs, or as
   unknown. Do not invent numbers.
6. **Compare on equal criteria** and recommend one option. If the Rust option's benefit is
   unmeasured, the recommendation is not the Rust option.
7. **Bound the commitment.** Set the pilot scope, baseline, success and abandonment criteria,
   decision date, and owner (see `incremental-migration-and-interop.md` for the boundary).

## 5. Defective case

```text
ADR-042: Rewrite the ingestion service in Rust

Context:  CompanyX reported 4x throughput after moving to Rust (blog, 2025).
          Rust is memory safe, which eliminates whole classes of bugs.
Decision: Rewrite ingestion-svc (Java, 38k LOC) in Rust over three quarters.
Success:  "Faster and safer."
Rollback: Not applicable; the old service is decommissioned at cutover.
```

Analysis:

1. **Constraint.** None is stated for this system. There is no incident data, no latency or
   cost baseline, and no defect class. The evidence class of the whole case is "external
   claim", which the board treats as a lead, not evidence.
2. **External benchmark.** CompanyX's workload, hardware, and baseline are unknown. A
   throughput figure from another system says nothing about this service's bottleneck. That
   bottleneck may be a database, the network, or garbage collection.
3. **"Memory safe".** The Java service is already memory safe in the sense the claim means.
   The property does not address any failure named in the ADR.
4. **No retain option and no smaller change.** The ADR cannot show that the rewrite beats
   tuning, profiling, or scaling the existing service.
5. **Success is unmeasurable**, and there is no abandonment criterion or owner.
6. **No recovery path.** Decommissioning at cutover makes every defect found after cutover an
   outage with no fallback.

## 6. Corrected approach

Do not rewrite the ADR to say "Rust, but measured later". Ask for the missing evidence and
reframe the decision:

```text
ADR-042 (revised): Ingestion throughput

Constraint:  p99 ingest latency exceeds the SLO at peak; cost per million events is
             above budget. Baseline to be recorded by <owner> before any change.
Options:     A. Retain + profile and tune (GC, batching, DB writes).
             B. Smallest change: move the hot JSON decoding step behind a bounded
                worker pool; measure.
             C. Rust sidecar for decoding only, behind a feature flag, same wire contract.
Decision:    A first. Revisit C only if A and B leave the measured bottleneck in
             CPU-bound decoding.
Success:     Measured against the recorded baseline, by <performance owner>.
Abandon C:   If C does not beat B on cost per successful event within one quarter.
Owner:       <named team>. Rollback for B and C: flag off, previous path unchanged.
```

The naive fix of keeping the rewrite but adding a benchmark afterwards is not enough. A
measurement taken after the investment cannot inform the investment, and without a baseline
the result cannot be interpreted.

## 7. Validation steps and expected behaviour

Nothing in this reference has been run. These are checks for the decision owner.

| Property | Test or check | Expected |
|---|---|---|
| Constraint is local | Link to incidents, defect counts, or a recorded measurement of this system | At least one local artifact. Otherwise the decision is "measure first" |
| Retain was evaluated | Options table row for retain, with cost and failure condition | Present and costed on the same criteria |
| Benefit is measurable | Baseline recorded, metric and method named, owner named | Baseline date precedes the change |
| Recovery at every step | For each step, the rollback action and the state it returns to | No step whose rollback is "finish the migration" |
| Abandonment | Condition plus decision date | Present and owned |

## 8. Valid and ambiguous cases

- **Valid: Rust is justified.** A C parser at a network boundary has a recorded history of
  memory-safety defects (for example, several out-of-bounds read fixes in its changelog and
  incident tracker). The proposal replaces only that parser with a safe-Rust crate behind the
  same function interface, keeps the C version selectable at runtime, and sets an abandonment
  date. The evidence is local, the scope is bounded, and the recovery path exists. Approve the
  pilot. Hand the FFI boundary to `rust-unsafe-ffi-soundness-agent`, since the boundary itself
  is unsafe code [RS-ARC-E07].
- **Valid: retain.** The service is I/O bound on its database, and the team has no Rust
  experience. Recommend retaining it and tuning the queries. That is a complete answer.
- **Ambiguous.** A team wants Rust for a new greenfield service. Its peers use Go, and nobody
  has a measured constraint. There is no retain option because nothing exists yet. The decision
  turns on staffing and operational ownership, not on language properties. Report it as a
  staffing and maintenance judgment for the engineering owner, and state that the board cannot
  establish a technical benefit either way.
- **Ambiguous: edition and toolchain policy.** Each crate chooses its own edition, and crates
  of different editions must interoperate [RS-ARC-E05]. Edition mismatch is therefore rarely a
  reason to avoid adoption. Toolchain and MSRV policy is a separate cost owned by
  `rust-build-release-agent`.

## 9. Recovery implications

- A rewrite without a retained fallback turns every post-cutover defect into an outage.
  Require the previous implementation to stay deployable until the pilot's success criterion
  is met.
- A stopped pilot leaves Rust code, build steps, and dependencies behind. The abandonment plan
  names who removes them and when, so dead code does not become unowned supply-chain surface
  (route to `rust-supply-chain-trust-agent`).
- If the decision is reversed, record which criterion triggered the reversal. That record is
  the evidence for the next decision.

## 10. Sources and evidence limits

- Soundness is the unsafe author's responsibility, so Rust's safety benefit depends on how much
  of the component is unsafe: [RS-ARC-E07].
- Build scripts are compiled and executed as part of the build: [RS-ARC-E08].
- Editions are chosen per crate and must interoperate: [RS-ARC-E05].
- No source here establishes that Rust is faster, cheaper, or less defect-prone for any
  particular system. Hiring cost, team ramp-up time, and migration effort are estimates the
  decision owner must supply. External benchmarks and case studies are leads, never evidence
  for this system.
