# vfa-engine

Presentation-free engine behind the Vanguard Frontier Agentic clients: catalog
loading, policy, federation, search, gates, persistence, subprocess supervision
and headless reporting. It was extracted from `vfa-tui` so the terminal client
and the GPUI desktop client share one implementation. It has no terminal or
windowing dependency.

## Consumers

- [`vfa-tui`](../vfa-tui/README.md) — the terminal client. It re-exports the
  engine modules under their old paths and enables the `report-cache` feature.
- [`vfa-desktop`](../vfa-desktop/README.md) — the GPUI desktop client. It
  depends on this crate with `default-features = false`.

## Version policy

The first releases are alpha prereleases (`0.1.0-alpha.N`), published by hand
from reviewed, merged `develop` after `cargo publish --dry-run`; the stable
release-plz flow on `master` is unchanged. A caret requirement on a prerelease,
such as `0.1.0-alpha.1`, also accepts later alphas of `0.1.0` and `0.1.0` itself.

The crate is 0.x. release-plz `semver_check` detects API-breaking changes
against the last crates.io release and bumps the minor version (0.x) instead of
the patch; it does not block the release, and the first release has no baseline.
Consumers use caret requirements, so they pick up compatible 0.x patch releases
and adopt a breaking minor release deliberately.

### Releasing and vfa-desktop

`tools/vfa-desktop` is outside the workspace, so release-plz does not update it.
After release-plz bumps the engine version, the same release PR must also:

1. set `vfa-engine`'s `version` in `tools/vfa-desktop/Cargo.toml` to the new version
   (`tests/check_bootstrap.py` requires them equal);
2. change the `vfa-engine` `version` line in `tools/vfa-desktop/Cargo.lock` to
   match and confirm it with `cargo metadata --locked` (`cargo update -p vfa-engine`
   also re-resolves unrelated dependency edges);
3. refresh the lockfile hash in `tools/vfa-desktop/provenance/toolkit.json`.

Otherwise the Desktop `--locked` CI jobs fail on that PR, as intended.

## Features

| Feature | Default | Effect |
| --- | --- | --- |
| `report-cache` | off | Writes the legacy CLI report cache (coverage and drift rows) into the SQLite index. Only the `vfa-tui` terminal adapter enables it. |

## Requirements

- Rust 1.97 or newer (`rust-version` in `Cargo.toml`).
- License: MIT OR Apache-2.0.

## Build and test

This crate is a member of the workspace rooted at `tools/vfa-tui`, which keeps
the single `Cargo.lock` and `target/` directory. Both crates are default
members, so plain cargo commands run from `tools/vfa-tui` cover both:

```bash
cd tools/vfa-tui
cargo fmt --all --check        # --all, matching CI
cargo clippy --all-targets -- -D warnings
cargo test
```

## Platform status

Evidence levels differ per platform; none of the rows below is native
acceptance.

| Platform | Evidence |
| --- | --- |
| Linux x86_64 | CI builds, lints and tests (`vfa-tui-ci.yml`). |
| macOS (`macos-latest` runner) | CI builds, lints and tests (`cross-platform-ci.yml`): compile and headless-test evidence only. |
| Windows (`windows-latest` runner) | CI builds and lints, and compiles the tests without running them (`cross-platform-ci.yml`): the limitations below make the engine fail closed at run time. |

## Known Windows limitations

Paths are relative to `tools/vfa-engine`.

- Integrity verification of a safe root is unsupported on non-unix targets
  (`src/engine/findings.rs`).
- Native file identity is unavailable on non-unix targets, so session snapshots
  cannot verify identity (`src/engine/session.rs`).
- Subprocess cancellation kills only the direct child. There is no Job Object
  yet, so grandchildren can survive (`src/subprocess/bounded.rs`,
  `src/subprocess/signal.rs`; spec task 2.3).
- There are no owner or ACL checks for private profile and journal files. The
  profile lock file gets a reparse-point check (`src/engine/profile.rs`); the
  journal only rejects symlinks (`src/persistence/operation_schema.rs`).
- Only `.exe` programs are admitted. `.cmd` and `.bat` shims such as `npm.cmd`
  are rejected by design (`src/subprocess/program.rs`). `vfa-tui` also spawns
  `npm` by bare name (`../vfa-tui/src/app.rs`), which Windows does not resolve
  to `npm.cmd`, so the TUI's script actions do not work on Windows yet.
- There is no parent-directory fsync and no detection of crash-left staging
  links (`src/persistence/operation_schema.rs`).
