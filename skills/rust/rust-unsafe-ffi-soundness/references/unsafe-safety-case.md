# Unsafe safety case

## 1. Failure this addresses

An `unsafe` block or `unsafe impl` is justified for the call sites its author had in mind, but
the safe API around it lets some other safe caller trigger undefined behaviour. Production
then shows crashes that cannot be reproduced, memory corruption on one platform only, or
silently wrong data. A common route is a compiler error that was silenced rather than
answered: `unsafe impl Send` is added so that a `tokio::spawn` compiles, and nobody states
why the type is actually safe to move between threads.

The decision this reference supports: **does the exposed safe abstraction admit any safe
client that can trigger undefined behaviour, and has the author written an argument that
rules that out?** Unsafe code is sound only if no safe client can trigger UB through
it [RS-UFF-E01]. Soundness is a property of the abstraction, not of today's callers.

## 2. Applicability

- Any crate with `unsafe` blocks, `unsafe fn`, `unsafe impl` (especially `Send` and `Sync`),
  or `unsafe trait`. It includes dependencies whose unsafe code the project relies on through
  a safe wrapper it owns.
- The unit of review is the **material boundary**: the smallest module whose private fields
  and functions together uphold the invariant. Code outside that module that can reach the
  fields from safe code is part of the boundary.
- FFI ownership, callback teardown, and unwinding are covered in
  `ffi-boundary-lifetime-and-unwinding.md`. Atomics memory-ordering arguments are in scope
  here. Choosing and interpreting Miri, Loom, or Kani runs belongs to `rust-verification-agent`.

## 3. Invariant

Each material boundary has a written safety case with five parts:

| Part | What it states | Defect if missing |
| --- | --- | --- |
| Caller obligations | What an `unsafe fn` caller must guarantee, stated in UB terms | Safe wrapper exposes an obligation nobody discharges |
| Callee guarantees | What the safe API promises every safe caller | Soundness cannot be judged against anything |
| Target assumptions | Pointer width, alignment, threading model, C library version, panic strategy | Correct on one target, UB on another |
| Alternatives | Why a safe construct (`Arc`, `Mutex`, channel, `spawn_local`) was rejected | `unsafe` used where a safe design existed |
| Counterexamples tried | Adversarial safe clients the author attempted and why each fails | Argument covers only the happy path |

A comment that says `// SAFETY: checked` has none of these parts. A `SAFETY` comment is
evidence only when it names the invariant, who upholds it, and why a safe caller cannot
break it.

## 4. Decision procedure

1. **Inventory.** List every `unsafe` token in the diff and in modules the diff touches. For
   each, find the boundary: which module's privacy makes the invariant hold.
2. **Name the UB at stake.** For each unsafe operation, write which listed undefined
   behaviour it could cause: data race, dangling or misaligned access, wrong ABI, and so
   on [RS-UFF-E02]. "Might crash" is not a precondition.
3. **Assign each precondition an upholder.** The type system, a private-field invariant, a
   runtime check, or the caller. If it is the caller, the function must be `unsafe fn` with
   the obligation documented. A safe `fn` may not push obligations onto safe callers.
4. **Write the adversarial client.** Using only the public safe API, try to break the
   invariant: move the value to another thread, leak it with `mem::forget`, swap it with
   `mem::swap`, panic mid-operation, re-enter from a callback, clone and drop out of order.
5. **Manual `Send`/`Sync`.** These traits are unsafe to implement, and a wrong impl can cause
   UB [RS-UFF-E08]. State which field made the auto trait absent (raw pointer, `Rc`,
   `UnsafeCell`) and why the reason it was absent does not apply. Check `Send` and `Sync`
   separately: transfer and shared access are different claims.
6. **Pinned and self-referential state.** If addresses are handed out, check the drop
   guarantee: pinned data stays valid at its address until its `drop` runs, and intrusive
   structures rely on `drop` to unlink [RS-UFF-E14]. The failure condition is storage reuse
   or invalidation without `drop`, not leaking: "Pinned data must be dropped before it is
   invalidated" [RS-UFF-E14]. `mem::forget` of a pinned box leaks storage that is never
   reused, which is fine. A safe API is unsound if it hands out an element's address while
   that element's storage can be reused without its `drop` running, for example a
   non-pinned value, or a guard whose `drop` unlinks and that can be `mem::forget`-ed while
   its referent goes out of scope.
7. **Grade the evidence.** A clean Miri run covers only the executions it ran. It does not
   catch every violation and cannot establish soundness [RS-UFF-E07]. The safety case remains
   the argument; test runs are supporting evidence.

## 5. Defective case

Adversarial scenario: **unsafe auto trait silences a compiler error.**

```rust
pub struct Session {
    raw: *mut ffi::lib_session,                 // C docs: "use a session only on the thread that created it"
    cache: Rc<RefCell<HashMap<u64, Entry>>>,    // also cloned into a UI-thread helper
}

// SAFETY: checked
unsafe impl Send for Session {}

impl Session {
    pub async fn refresh(self) { /* calls into the C library through `raw` */ }
}

pub async fn refresh_all(session: Session) {
    tokio::spawn(async move {
        session.refresh().await;                // the future may be polled on another worker thread
    });
}
```

Analysis:

- **Why the compiler refused.** `Session` was not `Send` because of the raw pointer and the
  `Rc`. Raw pointers are not `Send` mainly as a lint, so that types holding them are not
  marked thread-safe by accident. `Rc` is not `Send` because its refcount is shared and
  unsynchronized [RS-UFF-E08]. The `unsafe impl` overrides both reasons without addressing
  either.
- **The receiver matters.** `refresh` takes `self` by value, so the spawned future owns the
  `Session` and `Send` alone makes the spawn compile. If `refresh` took `&self`, the future
  would hold `&Session` across `.await`, and `&T` is `Send` only if `T` is
  `Sync` [RS-UFF-E19]. The same pattern then usually ends with an equally unjustified
  `unsafe impl Sync`, which is a second false claim to review separately.
- **The `Rc` path is a data race.** A clone of `cache` stays on the original thread. Two
  threads now update the same non-atomic refcount, which is undefined behaviour [RS-UFF-E02].
- **The raw-pointer path breaks the C contract.** The C library requires thread affinity.
  Calling it from another thread is outside its documented behaviour. What happens is
  **unknown** and project-specific, and it may differ between library versions.
- **The impl is global.** It does not apply only to this `tokio::spawn`. Every safe client
  can now pass a `Session` to `std::thread::spawn`. The abstraction is unsound by
  definition, because a safe client can trigger UB [RS-UFF-E01].
- **The comment carries no argument.** `// SAFETY: checked` names no invariant, upholder, or
  target assumption.
- **Assumption to verify.** That a Tokio task may be polled on a worker other than the one
  that spawned it is why `tokio::spawn` requires `Send`. It is design judgment here, because
  no row in this skill's ledger records it. Check it against the locked Tokio version.

## 6. Corrected approach

Rewriting the comment, or wrapping the fields in a `Mutex`, is not enough. A mutex gives
mutual exclusion, not thread affinity. The C library still sees calls from several threads,
and `Rc` inside a `Mutex` is still cloned outside it. The fix removes the false claim and
keeps thread-affine state on one thread:

```rust
// Session stays !Send. One dedicated thread owns it; others talk to it through a channel.
pub struct SessionHandle { tx: std::sync::mpsc::SyncSender<Command> }

pub fn start_session() -> SessionHandle {
    let (tx, rx) = std::sync::mpsc::sync_channel::<Command>(64);
    std::thread::spawn(move || {
        let session = Session::open();        // created and used on this thread only
        for cmd in rx { session.apply(cmd); }
    });
    SessionHandle { tx }
}
```

`Command` must be `Send`, which the compiler now checks. Alternatives to record in the safety
case: a thread-local executor (`spawn_local`), or replacing `Rc<RefCell<..>>` with
`Arc<Mutex<..>>` if the C library documents that a session may move between threads. `Arc`
alone is not enough: `Arc<T>` is `Send` only when `T` is `Send` and `Sync`, and `RefCell`
tracks borrows with non-atomic operations, so `Arc<RefCell<..>>` is still not
`Send` [RS-UFF-E17]. Only after both `Rc` and `RefCell` are gone is the raw pointer the sole
reason the auto trait is absent. In that case `unsafe impl Send` may be justified, but `Sync`
is a separate claim. The `SAFETY` comment must cite the C library documentation section and
version. This is design judgment. Sizing the channel and its
overload behaviour belongs to `rust-async-concurrency-agent`.

## 7. Validation steps and expected behaviour

Nothing below was run by this agent. Each row is a command or test for the change owner to run
in a trusted environment, and each is reported as passed, failed, or not run.

| Property | Test/command | Expected |
| --- | --- | --- |
| `Session` is not `Send` | Compile-fail test: `fn assert_send<T: Send>() {}` called with `Session` | Fails to compile; a test harness that expects a compile error passes |
| Thread affinity holds at runtime | Debug assertion: record `std::thread::current().id()` at `open`, assert it on every FFI call | No assertion fires under the concurrency test suite |
| Pure-Rust parts are UB-free on tested paths | `cargo +nightly miri test` on modules without FFI | No UB reported for those executions. This is not a soundness proof, and FFI calls are mostly unsupported [RS-UFF-E07] |
| Adversarial clients rejected | Tests that try `mem::forget`, `mem::swap`, and panic mid-operation through the public API | Each either fails to compile or leaves the invariant intact |

## 8. Valid and ambiguous cases

- **Valid:** a wrapper around a raw pointer to an immutable `'static` table that the C library
  exports as `const` data, never written after load. `unsafe impl Send` and `unsafe impl Sync`
  are justified because there is no mutation and no deallocation. The safety case must say
  both, and name the C header that declares the data `const`.
- **Valid:** a conditional impl in the style of the Rustonomicon's `Carton<T>`:
  `unsafe impl<T: Send> Send for Carton<T>`, where the type uniquely owns its pointee. The
  bound forwards the thread-safety question to `T` [RS-UFF-E08]. Do not flag the pattern
  itself.
- **Ambiguous:** the C library documentation says only "thread-safe". It may mean that a
  handle can move between threads (supports `Send`), or that concurrent calls on one handle
  are allowed (needed for `Sync`). Record it as **unknown** and ask for the exact doc text
  and version.

## 9. Recovery implications

- Undefined behaviour cannot be detected and repaired at runtime. Fixing it means removing
  the false claim, and removing a public `Send` impl is a breaking API change for
  downstream crates. Route the versioning decision to `rust-architecture-evolution-agent` and
  the release to `rust-build-release-agent`.
- Data written while memory was corrupted may itself be corrupt. Which records need
  reconciliation is a decision for the domain owner.

## 10. Sources and evidence limits

- Soundness definition: [RS-UFF-E01]. Listed UB (data races, dangling access, wrong ABI):
  [RS-UFF-E02].
- `Send`/`Sync` as unsafe traits; why raw pointers and `Rc` lack them: [RS-UFF-E08].
  `Arc<T>` needs `T: Send + Sync`, and `Arc<RefCell<T>>` is not thread-safe: [RS-UFF-E17].
  `T: Sync` if and only if `&T: Send`; `RefCell` is not `Sync`: [RS-UFF-E19].
- Pin drop guarantee: [RS-UFF-E14]. Miri scope and limits: [RS-UFF-E07].
- No source here establishes Tokio's work-stealing behaviour, any C library's threading
  contract, or the semantics of compile-fail test tooling. Those are design judgment or
  project-specific unknowns until their own documentation is supplied.
