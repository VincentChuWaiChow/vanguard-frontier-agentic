# report only builds inside the workspace

This is a small Cargo workspace: `ledger-core` (shared primitives, with an optional
`checksum` feature), `audit`, and `report`.

`cargo build --workspace` is green, but `cargo build -p report` fails on its own with
"cannot find function `checksum` in crate `ledger_core`". A downstream project that
depends on `report` by path, outside this workspace, can't build it either. It looks
like `report` only compiles in CI because some other crate in the workspace switches
the feature on.

Please fix `report` so that it builds and its tests pass on their own
(`cargo build -p report`, `cargo test -p report`) and for an external consumer that
depends on `report` alone, and so that `report::render` keeps its current output.

Constraints:

- Don't change `ledger-core`'s default features and don't make `checksum`
  unconditional. Crates that use `ledger-core` with default features must keep getting
  it without checksum. Leave `crates/core` and `crates/audit` alone.
- Keep the fix in `crates/report` (or the workspace manifest if you really need to).
- If `Cargo.lock` changes, tell me what changed and why. If it doesn't change, say so.
- Everything must work with `--offline`; don't add any external dependency.
