# State-machine oracles for queues and workers

## 1. Failure this addresses

A bounded queue, a worker pool, or a shutdown sequence ships with tests that pass, and a
boundary defect reaches production: the queue admits `capacity + 1`, an item vanishes when
`close` races a drain, a rejected submit still leaves a slot taken. The misleading success
signals: three or four example-based tests (submit, receive, assert equal), a green
`cargo test`, and coverage that touches every line. Hand-picked examples avoid the boundary and
the interleaving of operations that exposes the defect. This guide is the test edit: build a
small reference model, generate operation sequences, and compare the system with the model
after every step. It writes tests only; it never edits production code.

## 2. Applicability

- Rust 1.100.1; tests run by `cargo test`, which runs `#[test]` functions in multiple threads
  [RS-TIMP-E08]. tokio 1.54.2 for async variants (`#[tokio::test]`).
- Trigger: a component with a finite state (capacity, open/closed, queued items, in-flight
  count) and a public operation set (submit, take, close, shutdown). A test must pin its
  behaviour, or a defect was fixed and needs a regression test.
- Exclusion: pure functions (use a plain example or round-trip law), and data races inside
  one primitive (use loom, see the scheduling guide). Do not use this for I/O against a live
  service; the model must run in memory.

## 3. Invariant

For every sequence of public operations the test generates, the observable result of each
operation (accepted, overloaded, closed, the item received, the final drained set) equals the
result the reference model computes from the same sequence. Observable failure: any step
where the system and the model disagree, reported with the seed and the shortest known
sequence. Owner: the test module; the model is part of the test, written from the
specification (capacity N, FIFO, closed refuses new but keeps buffered).

## 4. Decision procedure

1. Read the specification the production code states (doc comment, issue, contract). Write the
   model's rules down as comments before coding it. If no specification exists, stop and
   report: a model copied from the implementation proves nothing.
2. Enumerate the operations and their observable results. Use the same result type the
   public API returns (for example `Admit::{Accepted, Overloaded, ShuttingDown}`), never an
   internal counter.
3. Write the model as the simplest thing that can be right: a `VecDeque<u32>` plus a `closed`
   flag and a capacity. No threads, no channels, no clock.
4. Decide what is deterministic. Single-threaded sequences against a parked or step-driven
   consumer are exactly comparable. A truly concurrent run compares only invariants
   (nothing lost, nothing duplicated, per-producer order preserved). A panic inside a worker
   thread reaches the test only through `join`'s `Err`, so join every thread and unwrap
   [RS-TIMP-E09].
5. Choose the generator: a seeded PRNG you own (a 10-line splitmix or xorshift in the test
   file) so the seed is printed and replayable, with operations weighted toward the boundary
   (`capacity` and `capacity + 1` submits, close while full). Third-party generators such as
   proptest are design judgment: they bring shrinking and seed persistence, but their
   behaviour is not documented in this skill's sources, so check the locked version's docs.
6. Define a seeded defect for each rule (step 7 of the edit) before trusting the test.
7. Stop and report if the production API cannot be driven step-wise (no way to park the
   consumer, no injectable clock). Record the needed seam; do not edit production code.

## 5. Defective case

```rust
#[test]
fn queue_works() {
    let (q, rx) = Queue::with_capacity(4);
    assert!(matches!(q.submit(1), Admit::Accepted));
    assert!(matches!(q.submit(2), Admit::Accepted));
    assert_eq!(rx.recv().unwrap(), 1);
    assert_eq!(q.len(), 1);               // compares the queue with itself
}
```

Failure mechanism: the test never reaches capacity, never closes, and `q.len()` is a value
the implementation produced, so an off-by-one that admits five items, or a close that drops
the buffer, leaves it green. Seeded defect `cap + 1` in `with_capacity` passes this test.

## 6. Corrected approach

Model and driver, change only the decisive property: the expected value comes from a
second, simpler implementation.

```rust
#[derive(Clone, Copy, Debug)]
enum Op { Submit(u32), Take, Close }

struct Model { buf: std::collections::VecDeque<u32>, cap: usize, closed: bool }
impl Model {
    fn submit(&mut self, v: u32) -> Admit {
        if self.closed { Admit::ShuttingDown }
        else if self.buf.len() == self.cap { Admit::Overloaded }
        else { self.buf.push_back(v); Admit::Accepted }
    }
    fn take(&mut self) -> Option<u32> { self.buf.pop_front() }   // buffered items survive close
}

fn run(seed: u64, ops: &[Op]) -> Result<(), String> {
    let (q, rx) = Queue::with_capacity(4);
    let mut m = Model { buf: Default::default(), cap: 4, closed: false };
    for (i, op) in ops.iter().enumerate() {
        match *op {
            Op::Submit(v) => { let (a, b) = (q.submit(v), m.submit(v));
                if a != b { return Err(format!("seed={seed} step={i} {op:?}: sys={a:?} model={b:?}")); } }
            Op::Take => { let (a, b) = (rx.try_recv().ok(), m.take());
                if a != b { return Err(format!("seed={seed} step={i} take: sys={a:?} model={b:?}")); } }
            Op::Close => { q.close(); m.closed = true; }
        }
    }
    Ok(())
}
```

Edit steps: (1) add the model and `Op`; (2) add a `gen_ops(seed, len)` using your own PRNG with
`Submit` and `Take` weighted so the queue reaches full often; (3) loop seeds `0..500`, call `run`, and `panic!` with the `Err` text so the
seed appears in the failure output; (4) for async, drive the consumer with `try_recv` or a
step channel, and compare `try_send`/`try_reserve` results with the model
[RS-TIMP-E11] [RS-TIMP-E12]; after `close` the model keeps buffered items and the test takes
them until `None` [RS-TIMP-E13]; (5) add a fixed regression test for every seed that ever
failed. Cost: about 60 lines per component and one slow-ish test; remaining assumption is that
the spec in step 4 is right.

## 7. Validation steps and expected behaviour

1. `cargo test <name>` on correct code: all seeds pass.
2. Run the test against seeded defects through a switch the project already provides, such as
   a defect feature (`cargo test --features <defect>`): capacity off by one, `close` clearing
   the buffer, `Overloaded` leaving the item in the queue. Production `src/**` is outside this
   writer's scope, so never edit it to seed a defect and never copy it into a scratch crate; if
   the project has no switch, list each defect for the owner as a check marked NOT RUN. Expected: each fails
   with a message naming a seed and step. A defect that still passes means the generator never
   reaches that state; raise the weight of `Submit` or lengthen sequences.
3. Rerun without the defect switch to green; `git diff` must show no production change.
4. Add a fixed test that calls `run(<failing seed>)` and confirm the same step fails under the
   defect, which proves the failure is replayable. A `SEED=<n>` prefix is outside the host
   policy; the fixed test is also the regression test step 5 of the edit steps asks for.
5. `cargo clippy --all-targets` and `cargo fmt --check`.

Reading a failure: `sys=Accepted model=Overloaded` at step N means the system admitted past
capacity; `sys=None model=Some(x)` after `Close` means buffered work was lost. Limits: this
checks a single-threaded schedule against a model; it says nothing about races, which need the
scheduling guide, and 500 seeds is a sample, not a proof.

## 8. Valid and ambiguous cases

- Valid: comparing a hand-written ring buffer with `VecDeque` as the model, since the two share
  no code.
- Valid: asserting a relation (`submitted == taken + overloaded_rejected + still_buffered`)
  instead of exact values when exact order is nondeterministic.
- Ambiguous: a model that wraps the same inner type the implementation uses (both call
  `VecDeque`). The resolving fact is whether the model reproduces the boundary rule itself
  (capacity check, closed flag) or delegates it; delegating makes it self-confirming.

## 9. Recovery implications

If the new test fails on correct-looking code, do not weaken the model; decide whether the
specification or the code is wrong and report both readings. Do not delete a failing seed
test to go green. If a seeded defect survives, record the surviving mutant in the report as an
untested rule. The test file is additive and reverts cleanly; no data or interface is touched.

## 10. Sources and evidence limits

- `cargo test` runs tests on multiple threads: [RS-TIMP-E08]. Panic propagation through
  `join` when checking worker threads: [RS-TIMP-E09]. Overload results to model:
  [RS-TIMP-E11] [RS-TIMP-E12]. Close-then-drain semantics to model: [RS-TIMP-E13].
- Model-based testing technique and generator weighting are design judgment. No source here
  specifies proptest or other crate behaviour; verify against the locked version.
- Open: the model encodes the spec as stated in the code; if the spec is wrong, the test
  agrees with the wrong spec.
