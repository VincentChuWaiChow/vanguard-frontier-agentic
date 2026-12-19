# Task 3.3: no-install dependency and integrity findings preparation

## Admission and pre-implementation contract

The user's three-task approval admits an engine-only slice over the existing
immutable snapshot APIs. Full task 3.1/native prerequisites stay pending.

Owned code: `tools/vfa-tui/src/engine/findings.rs` and
`tools/vfa-tui/tests/relationship_integrity.rs`. Narrow corrections in
`tools/vfa-tui/src/federation/dep_graph.rs` or `integrity.rs` are permitted only
when necessary; preserve existing public behavior for legacy consumers. Parent
owns module exports. Existing snapshot read APIs are frozen for this worker;
task 3.2 changes are additive and not its prerequisite.

Before implementation all following criteria are **UNVERIFIED**:

1. Reuse graph/hash algorithms with exact deterministic nodes/edges/cycles and
   source provenance. Unresolved references and cross-collection ID ambiguity
   remain named findings, not silently overwritten identities.
2. Real fixture files yield matched, mismatched and missing results. Absent,
   malformed, partial or unreadable manifests/inputs cannot yield healthy zeros.
3. Reject traversal, absolute/drive-like paths, escaping symlinks and special
   files; distinguish inaccessible/unsupported from missing. Bound reads and
   avoid check-then-open path races using owned no-follow handles where supported.
   Unsupported platforms fail closed rather than claim native verification.
4. Browsing/findings never executes content, opens links, writes targets or
   accesses the network. Retain captured snapshot provenance and explicit
   filesystem-observation limits; do not imply a multi-file atomic snapshot.

Graders: `cargo test --locked --offline --test relationship_integrity`, full
default/engine suites, strict all-target clippy, fmt and source/scope checks.
Parent owns integrated failures. Distinguish missing-API compile RED from actual
runtime failure; Unix-only checks do not prove macOS/Windows behavior.

Results and exact evidence will be appended after verification.

## Primary-source grounding

Parent Context7 lookup used Rust standard-library documentation for unique
owned-descriptor transfer: [FromRawFd](https://doc.rust-lang.org/stable/std/os/fd/trait.FromRawFd.html).
The [Linux open/openat manual](https://man7.org/linux/man-pages/man2/open.2.html)
was checked for descriptor-relative prefix traversal, no-follow behavior and
nonblocking/close-on-exec flags. These sources explain the chosen API boundary;
they do not prove implementation race coverage or another platform's behavior.

## Implementation and capability results

**PASS (scoped):** dependency findings reuse `DependencyGraph` construction/
cycle algorithms with sorted projections, captured collection hashes/status,
source paths, named unresolved references and cross-collection ID collisions.
Collisions block ambiguous untyped graph construction. Partial/unavailable/stale
inputs cannot be represented as complete healthy findings.

Integrity findings validate the supported manifest shape/version/algorithm,
report per-file expected/actual hashes and sizes as Pass/Fail/Missing/Unavailable,
and stream SHA-256 through an 8 KiB buffer with a hard 16 MiB per-file ceiling.
Unix directory-relative no-follow handles reject traversal, drive-like paths,
symlinks and special files. Held root identity is checked against the captured
source; owned descriptors close once. No legacy verifier/graph APIs changed.

TDD: `3.3/runtime-red.log` demonstrates a synthetic traversal read by the old
verifier; the final adapter regression rejects that path. Missing-API compile
RED is separate. `engine-green.log` and `default-green.log` each pass 14
contracts; parent full suites also execute deterministic NotFound/PermissionDenied
classification. Sparse oversized files, malformed/missing manifests, symlinks/
FIFO, replaced roots, partial inputs, collisions, edges/cycles and hashes are
asserted. Permission classification is not an OS permission/emulation proof.

Limits: no non-Unix safe backend, aggregate-digest verification, filesystem
sandbox, hard-link/mount exclusion, atomic multi-file snapshot or guarantee
against concurrent in-place modification. The implementation explicitly reports
these observation limits; no native cross-platform/race stress proof is claimed.

## Integrated checks and handoff

See the [parent integrated result](../../../../.workflow/ultracode/gpui-desktop/final-report.md) for exact complete-suite, strict lint,
feature-boundary, package, repository and scope commands/status. Parent rerun:
1,168 default / 947 engine tests pass, zero failures, one existing ignored
doctest each; both clippy modes pass. Targeted capability commands:

```sh
cargo test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --test relationship_integrity
cargo test --manifest-path tools/vfa-tui/Cargo.toml --locked --offline --no-default-features --test relationship_integrity
```

No native/GUI/MSRV/coverage or allocator instrumentation acceptance is inferred.
Full task stays unchecked. Task-local RED/GREEN logs are under ignored
`tools/vfa-tui/target/no-install-three/3.3/`.

Note (2026-12-10): two integrity implementations remain. Of the graph and hash
code, only `DependencyGraph` is shared; both hash with SHA-256 through the
`sha2` crate, but no hashing function is shared. The rest is separate. The
"never executes content" Negative is checked by reading the source, not by a
test.

Note (2026-12-10): corrections in `engine/findings.rs`:

- A manifest whose root file has more than one path component, or whose tree
  file lies outside its tree, is unavailable.
- Parent directories are opened with `O_PATH` on Linux and Android, so a
  search-only parent is traversed as path resolution would. Other Unix systems
  still open it for reading.
- The leaf open adds `O_NOCTTY`, so a tty at a listed path cannot become the
  controlling terminal.
- A repeated catalog reference yields one edge. An unresolved reference stays
  a named finding and no longer makes quality PARTIAL (tasks.md: unresolved
  references remain findings).

Tests in `tests/relationship_integrity.rs`:
`missing_malformed_unsupported_and_incomplete_manifests_are_unavailable`,
`search_only_parent_directory_is_traversed_like_path_resolution`,
`tty_at_manifest_path_never_becomes_controlling_terminal` and
`repeated_catalog_reference_yields_one_edge_and_unresolved_stays_a_finding`.
`exact_graph_provenance_and_traversal_are_snapshot_bound` now also pins the
exact asset provenance (id, collection and path); its exact graph and traversal
values were already pinned.

Note (2026-12-19, Windows backend): the non-Unix safe backend now exists for
Windows. `fs_identity::open_child_no_follow` opens one component relative to a
held parent handle (`NtCreateFile` with `RootDirectory`, `FILE_OPEN_REPARSE_POINT`,
`FILE_OPEN_NO_RECALL` for files only, because with `FILE_DIRECTORY_FILE` it
fails with os error 87), and `SafeRoot` in `findings.rs` shares the lexical
policy, bounded read, before/after check and identity rechecks with Unix; the
Unix diff was pure code motion. On the reference host the 13 platform-neutral
`relationship_integrity` tests and 5 new Windows tests pass (junction refused as
parent and entry, directory entry and file parent Unavailable, root replaced by a
junction or a copy never rebinds, file symlink refused or SKIP on os error 1314,
case-differing name observed as Pass). A unit test renames the held parent away
and puts a decoy at its name; a path-based open read the decoy and failed it.
An independent refuter killed mutants for dropped `FILE_OPEN_REPARSE_POINT`,
skipped kind checks, NotFound for every error and a plain path open; dropping the
per-file root recheck survived (defense in depth). Linux: 17/17 unchanged in WSL.
Not run: ReFS, FAT, network shares, cloud placeholders, accounts without the
bypass-traverse privilege. The task stays unchecked.
