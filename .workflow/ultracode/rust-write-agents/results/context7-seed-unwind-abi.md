# Context7 seed: unwinding across `extern "C"` versus `extern "C-unwind"`

Date: 2026-12-18. Research log only; not used in the build guides (no natural fit).

## Context7

- `resolve-library-id` "Rust reference" returned `/websites/doc_rust-lang_stable_reference`
  (2910 snippets, 76.88), `/rust-lang/reference` (2965, 76.09), a DeepWiki mirror, and
  `/rust-lang/rust`. Used `/rust-lang/reference`.
- Requested version: none. Served: not reported; snippets cite
  `github.com/rust-lang/reference/blob/master/src/{items/functions,items/external-blocks,panic,behavior-considered-undefined}.md`
  (default branch). Content matched the live pages below.

## Primary pages (fetched 2026-12-18, `maxAge: 0`)

### Rust Reference, Functions, section "Unwinding" (`items.fn.extern.unwind`)
<https://doc.rust-lang.org/reference/items/functions.html#unwinding>

> "Most ABI strings come in two variants, one with an `-unwind` suffix and one without. The `Rust` ABI always permits unwinding, so there is no `Rust-unwind` ABI. The choice of ABI, together with the runtime panic handler, determines the behavior when unwinding out of a function."

Table (rows: panic runtime, ABI category, `panic`-unwind, native unwind (unforced)):

| panic runtime | ABI | `panic`-unwind | Native unwind (unforced) |
| --- | --- | --- | --- |
| `panic=unwind` | unwinding | unwind | unwind |
| `panic=unwind` | non-unwinding | abort (see notes below) | undefined behavior |
| `panic=abort` | unwinding | `panic` aborts without unwinding | abort |
| `panic=abort` | non-unwinding | `panic` aborts without unwinding | undefined behavior |

Category definitions: "unwinding" = `"Rust"`, `"C-unwind"`, any ABI with `-unwind` in its name;
"non-unwinding" = all other ABI strings, "including `"C"` and `"stdcall"`". The `panic`-unwind
column covers `panic!` and other panicking operations such as "out-of-bounds array indexing or
integer overflow". Forced unwinding (`longjmp` on Windows, `pthread_exit` in glibc) is excluded
from the native column.

Note (`items.fn.extern.abort`): "With `panic=unwind`, when a `panic` is turned into an abort by a
non-unwinding ABI boundary, either no destructors (`Drop` calls) will run, or all destructors up
until the ABI boundary will run. It is unspecified which of those two behaviors will happen."

### Rust Reference, External blocks, ABI (`items.extern.abi.unwind`)
<https://doc.rust-lang.org/reference/items/external-blocks.html#abi>

> "`extern "C-unwind"` and `extern "system-unwind"` — Identical to `"C"` and `"system"`, respectively, but with different behavior when the callee unwinds (by panicking or throwing a C++ style exception)."

Platform ABIs (`aapcs`, `cdecl`, `fastcall`, `stdcall`, `sysv64`, `thiscall`, `win64`) have `-unwind` variants.

### Rustonomicon, FFI, "FFI and unwinding"
<https://doc.rust-lang.org/nomicon/ffi.html#ffi-and-unwinding>

> "If you expect Rust `panic`s or foreign (e.g. C++) exceptions to cross an FFI boundary, that boundary must use the appropriate `-unwind` ABI string. Conversely, if you do not expect unwinding to cross an ABI boundary, use one of the non-`unwind` ABI strings."
>
> "Compiling with `panic=abort` will still cause `panic!` to immediately abort the process, regardless of which ABI is specified by the function that `panic`s."
>
> "If an unwinding operation does encounter an ABI boundary that is not permitted to unwind ... `panic` will cause the process to safely abort. A foreign exception entering Rust will cause undefined behavior."

Also: `catch_unwind` interaction with foreign exceptions "is undefined".

## Answer, as the sources state it

- Rust panic (`panic=unwind`) reaching an `extern "C"` (non-unwinding) boundary: **abort**, not UB
  (Reference table; Nomicon "safely abort"). Whether destructors up to the boundary run is
  unspecified.
- Rust panic reaching `extern "C-unwind"`: **unwinds** past the boundary (permitted).
- Foreign (e.g. C++) exception entering Rust through a non-unwinding boundary: **undefined
  behavior**.
- `panic=abort`: panic aborts without unwinding for both ABIs.

## Context7 vs primary

Context7 also served the Reference "Panic strategy > Unwinding across FFI boundaries" text
(<https://doc.rust-lang.org/reference/panic.html>, not fetched directly by me) and
"Behavior considered undefined" ("unwinding past a stack frame that does not allow unwinding, e.g.
calling a `"C-unwind"` function imported or transmuted as a `"C"` function"). Those two are
Context7-only here (uncorroborated by my fetch); the table, ABI list and Nomicon quotes are
corroborated. No disagreement found.
