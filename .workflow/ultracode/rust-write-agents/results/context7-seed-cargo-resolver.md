# Context7 seed: Cargo resolver "2" and feature unification

Date: 2026-12-18. Consumer: `rust-build-implementation` (RS-BIMP). Research log only.

## Context7

- `resolve-library-id` "cargo" returned `/rust-lang/cargo` (6626 snippets, High, 74.04),
  `/websites/doc_rust-lang_cargo` and `/websites/rs_cargo`. Used `/rust-lang/cargo`.
- Requested version: none passed (latest). Served version: **not reported**; every snippet cites
  `github.com/rust-lang/cargo/blob/master/doc/book/src/reference/{features,resolver}.md`,
  i.e. repository default branch, not a release tag.

| Narrow question | Served | Matches primary page? |
| --- | --- | --- |
| How resolver "2" changes unification for build-deps, dev-deps, target-specific deps | features.md "Feature resolver version 2": target-specific features for targets not built ignored; build-dependencies and proc-macros do not share features with normal deps; dev-dependencies do not activate features unless building a target that needs them. resolver.md examples (`log` build-dep with `std`; `serde` dev-dep with `std`, unified for `cargo test` / `--all-targets`; `common` with `cfg(windows)` `f2`) | Yes |
| Do features still unify across workspace members built together | resolver.md "Features": "When building multiple packages in a workspace (such as with `--workspace` or multiple `-p` flags), the features of the dependencies of all of those packages are unified ... build them via separate `cargo` invocations." Also served unstable `resolver.feature-unification` (`selected` default / `workspace` / `package`, needs `-Z feature-unification`, nightly) | Yes (stable text); unstable setting not used |

## Primary pages (fetched 2026-12-18, `maxAge: 0`)

- <https://doc.rust-lang.org/cargo/reference/resolver.html>
  - Features: graph for `Cargo.lock` built as if all features of all workspace members are enabled; a second run decides compile features. Multiple `-p`/`--workspace` unify (quoted above).
  - Feature resolver version 2: version "1" unifies "no matter where it is specified"; "2" avoids target-specific (non-built target), build-dependency/proc-macro, and dev-dependency unification (dev unified when "currently being built", e.g. `cargo test`, `cargo build --all-targets`).
  - Resolver versions: "1" (default); "2" (edition 2021 default); "3" (edition 2024 default, Rust 1.84+, changes `incompatible-rust-versions` default to `fallback`). "The resolver is a global option that affects the entire workspace ... only the value in the top-level package will be used"; virtual workspace: set in `[workspace]`. MSRV note: resolver "2" requires 1.51+.
- <https://doc.rust-lang.org/cargo/reference/features.html>
  - Feature unification: union of features; features should be additive; mutually exclusive features -> `compile_error!` or alternatives.
  - Resolver version 2 command-line flags: with "2", `--features` works for any `-p`/`--workspace`-selected package; `--no-default-features` disables defaults for all workspace members; with "1" only the current-directory package.
  - Build scripts: `CARGO_FEATURE_<name>`.

## Disagreements and gaps

- No factual disagreement between Context7 and the live pages.
- Context7 does not state a served release; "default branch" is inferred from the source URLs.
- Neither source states what a **single** `-p <crate>` build unifies. The docs say multiple
  selections unify; that a single selection does not pull in siblings is an inference. The build
  guides therefore call it an inference and require a probe (`cargo tree -p <crate> -e features -i <dep>`).
- Not claimed anywhere: that resolver "2" fixes feature leaks between workspace members built
  together. It does not; the doc says the opposite.
