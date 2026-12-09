# FFI boundary: ownership, callback lifetime, and unwinding

## 1. Failure this addresses

Three FFI failures pass review and testing, then crash in production:

- **Callback outlives owner.** Rust registers a callback with a C library, passing
  `Box::into_raw(state)` as `user_data`. Teardown frees the state before the library has
  stopped calling back, and the next callback dereferences freed memory.
- **Allocator mismatch.** A C-allocated string is reclaimed with `CString::from_raw`.
- **Unwinding across the boundary.** A Rust panic or a C++ exception reaches a frame whose ABI
  does not permit unwinding.

Decision supported: **for each boundary, who frees each object, how long callback state
must live, and what happens when either side panics or throws?**

## 2. Applicability

- `extern` blocks, exported `extern "C"` functions, and function pointers passed to foreign
  code, hand-written or generated. Read the profile's `panic` strategy from `Cargo.toml`.
- The foreign library's contract (which thread runs callbacks, whether unregistering waits
  for callbacks already in progress, how its strings are freed) is a **project-specific
  unknown** until its documentation and version are supplied.
- Pure-Rust invariants and manual `Send`/`Sync`: `unsafe-safety-case.md`.

## 3. Invariant

| Concern | Must hold | Basis |
| --- | --- | --- |
| Freeing | Each allocation is freed by the allocator that made it, with the same layout | [RS-UFF-E12] [RS-UFF-E11] |
| Box ownership | `Box::from_raw` only on pointers from `Box::into_raw`, exactly once | [RS-UFF-E09] [RS-UFF-E10] |
| Callback state | Valid until the last invocation that can still run has returned | Dangling access is UB [RS-UFF-E02] |
| Unwinding | No unwind crosses a frame whose ABI does not permit it | [RS-UFF-E03] [RS-UFF-E04] |
| Layout | Types whose fields the foreign side reads or writes (by value or through a pointer) are `repr(C)` or primitives; pointees passed only as opaque handles (e.g. `user_data`) need no particular layout | [RS-UFF-E13] |
| Foreign slices | A foreign `(ptr, len)` pair is checked for null before `slice::from_raw_parts`, even when `len` is 0, unless the library documents that it never passes NULL | [RS-UFF-E18] |

## 4. Decision procedure

1. **List boundaries.** Each `extern` item and each function pointer passed out, with its
   direction (Rust calls C, or C calls Rust) and ABI string. Signatures in an `extern` block
   are the author's responsibility, and a wrong signature can be undefined behaviour. An item
   declared `safe` inside an `unsafe extern` block is a soundness claim that needs the same
   argument as a safe wrapper [RS-UFF-E16].
2. **Allocation table.** For each pointer that crosses: who allocated it, who frees it, and with
   which function. Rust-allocated memory goes back to Rust. `CString::into_raw` output must
   return through `CString::from_raw`, never C `free()`. C-allocated memory goes back through
   the library's own free function [RS-UFF-E11] [RS-UFF-E12].
3. **Layout.** Default-representation types have no guaranteed field order [RS-UFF-E13].
   `Box<T>` in signatures is acceptable for Rust-defined functions called from C, and should
   be avoided in declarations of C-defined functions [RS-UFF-E10].
4. **Callback lifetime.** For each registration, record: the `user_data` owner, the thread on
   which callbacks fire (this decides whether the state needs `Send` and `Sync`), and whether
   unregistration waits for callbacks already running. Teardown must be **unregister,
   confirm quiescence, then free**.
5. **Unwinding table.** For each boundary, record the ABI, the panic strategy, and whether the
   other side can throw:
   - Rust panic reaching an `extern "C"` frame under `panic=unwind`: the process aborts. That
     is defined behaviour but a whole-process crash, and whether destructors up to the
     boundary run is unspecified [RS-UFF-E03].
   - Foreign exception unwinding into a function declared `"C"`: undefined
     behaviour [RS-UFF-E03] [RS-UFF-E04].
   - `"C-unwind"` differs from `"C"` only in what happens when the callee
     unwinds [RS-UFF-E05]. It is wrong if the code on the other side was built without
     unwind support [RS-UFF-E04].
6. **Resolve the source conflict.** Apply the Reference, and record the Rustonomicon wording as
   `CONFLICT` [RS-UFF-E06] (see section 10).

## 5. Defective case

Adversarial scenario: **FFI callback outlives owner**, plus an allocator mismatch.

```rust
unsafe extern "C" {
    fn lib_register(cb: extern "C" fn(*mut c_void, *const u8, usize), ud: *mut c_void) -> u32;
    fn lib_unregister(id: u32);
    fn lib_last_error() -> *mut c_char;   // docs: free with lib_free_msg
    fn lib_free_msg(p: *mut c_char);
}

pub struct Subscription { id: u32, state: *mut Handler }

impl Drop for Subscription {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.state)) };  // (1) free state
        unsafe { lib_unregister(self.id) };          // (2) then unregister
    }
}

extern "C" fn on_event(ud: *mut c_void, data: *const u8, len: usize) {
    let h = unsafe { &mut *(ud as *mut Handler) };
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    h.handle(bytes).expect("handler failed");        // can panic
}

fn last_error() -> String {
    let p = unsafe { lib_last_error() };
    unsafe { CString::from_raw(p) }.into_string().unwrap_or_default()
}
```

Findings:

- **Use after free.** Between (1) and (2) the library can fire `on_event` on its own thread,
  which reads freed memory: a dangling access, undefined behaviour [RS-UFF-E02].
- **Swapping (1) and (2) may not be enough.** If `lib_unregister` only prevents *new*
  callbacks, one already running on another thread can still be using `Handler`.
- **Threading.** If callbacks fire on a library thread, `Handler` must be `Send`, and `&mut`
  access must not race with Rust-side use [RS-UFF-E08]. Nothing here establishes either.
- **Unchecked foreign slice.** `slice::from_raw_parts` requires `data` to be non-null and
  aligned even when `len` is 0, and pointers from foreign code to empty collections are not
  guaranteed to be non-null [RS-UFF-E18]. If the library may call back with `(NULL, 0)` for an
  empty event, this line is undefined behaviour, and `catch_unwind` cannot contain it.
  Check for null unless the library documents that it never passes NULL.
- **Panic at a `"C"` boundary.** `expect` can panic. Under `panic=unwind` that aborts the
  process, destructors may not run, and one bad message stops the service [RS-UFF-E03] [RS-UFF-E15].
- **Allocator mismatch.** `CString::from_raw` on a string allocated by the library is likely
  undefined behaviour or allocator corruption [RS-UFF-E11].

## 6. Corrected approach

```rust
impl Drop for Subscription {
    fn drop(&mut self) {
        // Library contract (cite doc section + version): returns only after in-flight
        // callbacks have returned and none can start.
        unsafe { lib_unregister(self.id) };
        drop(unsafe { Box::from_raw(self.state) });     // freed exactly once, after quiescence
    }
}

extern "C" fn on_event(ud: *mut c_void, data: *const u8, len: usize) {
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let h = unsafe { &*(ud as *const Handler) };    // shared access; Handler: Sync
        // from_raw_parts needs a non-null pointer even for len == 0; C may pass (NULL, 0).
        let bytes: &[u8] = if data.is_null() {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(data, len) }
        };
        h.handle(bytes).is_ok()                         // the error value drops in here
    }));
    match outcome {
        Ok(true) => {}
        Ok(false) => record_callback_failure(),         // must not panic: nothing guards it
        Err(payload) => {
            record_callback_failure();
            // Dropping a panic payload can itself panic, and that panic would abort at
            // this "C" boundary [RS-UFF-E15]. Leak it: a bounded cost per failure.
            std::mem::forget(payload);
        }
    }
}

fn last_error() -> Option<String> {
    let p = unsafe { lib_last_error() };
    if p.is_null() { return None; }
    let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { lib_free_msg(p) };                          // freed by the allocator that made it
    Some(s)
}
```

Why the naive fixes fall short:

- **Reordering only** is correct only if unregistration waits for callbacks in progress.
  Otherwise the state needs shared ownership (an `Arc` the callback holds while running) or
  an intentional, bounded leak. Design judgment; the owner chooses.
- **`catch_unwind` alone** does nothing under `panic=abort`, and catching a foreign exception
  is unspecified [RS-UFF-E15] [RS-UFF-E04].
- **Changing `"C"` to `"C-unwind"`** lets a panic leave Rust. That is undefined behaviour if the
  C caller was built without unwind support [RS-UFF-E04].

## 7. Validation steps and expected behaviour

Nothing below was run by this agent; the change owner reports each as passed, failed, or not run.

| Property | Test/command | Expected |
| --- | --- | --- |
| No callback after free | Stress test: register, fire callbacks from the library thread, drop during the burst, repeat | No crash; a debug canary in `Handler` is never read after drop |
| Panic contained | Inject a handler that panics | Failure recorded; process continues; no unwind reaches C |
| Payload disposal contained | Inject a handler that calls `panic_any` with a payload whose `Drop` panics, and one returning an error whose `Drop` panics | Failure recorded; process continues (dropping either outside the guard would abort) |
| Allocator pairing | Review the allocation table against the code | Every free call matches its allocator |
| Rust-side logic | `cargo +nightly miri test` on code with FFI mocked out | No UB on tested paths. FFI is mostly unsupported under Miri, and a clean run is not proof [RS-UFF-E07] |

## 8. Valid and ambiguous cases

- **Valid:** state registered once at startup with `Box::leak` and never unregistered: a
  bounded, intentional `'static` leak with no teardown race.
- **Valid:** a crate built with `panic=abort` and documented as crash-only, where the
  operational owner accepts that a panic at a `"C"` boundary restarts the process.
- **Ambiguous:** the library docs are silent on whether unregistering waits for running
  callbacks. Record **unknown**; do not mark teardown safe.

## 9. Recovery implications

An abort at a boundary drops in-flight work, and destructors may not run. Restart and
reconciliation belong to `rust-operational-reliability-agent`. A use-after-free may corrupt
state before the crash, so logs from that window are not trustworthy evidence.

## 10. Sources and evidence limits

- Rust panic at a `"C"` boundary aborts; foreign unwind is UB; destructors are unspecified:
  [RS-UFF-E03]. Wrong-ABI unwinding and catching foreign exceptions: [RS-UFF-E04] [RS-UFF-E15].
  `"C-unwind"` definition: [RS-UFF-E05].
- **CONFLICT [RS-UFF-E06].** The Rustonomicon says unwinding between Rust and another
  language is UB, without qualification. The Reference defines ABI-specific behaviour:
  abort for a Rust panic at a `"C"` boundary, and permitted unwinding through `"C-unwind"`.
  The Reference is normative and more specific, so it applies. The Rustonomicon's advice to
  catch panics at the boundary is still good practice for `"C"` boundaries.
- `unsafe extern` blocks, `safe` items, and signature responsibility: [RS-UFF-E16].
- Allocation and freeing: [RS-UFF-E09] [RS-UFF-E10] [RS-UFF-E11] [RS-UFF-E12]. Layout: [RS-UFF-E13].
  That opaque `user_data` pointees need no `repr(C)` is design judgment drawn from E13's scope:
  the layout rules matter only where the foreign side reads or writes fields.
- Non-null requirement of `slice::from_raw_parts` for foreign pointers: [RS-UFF-E18].
- No source here establishes any C library's callback threading or unregistration contract.
