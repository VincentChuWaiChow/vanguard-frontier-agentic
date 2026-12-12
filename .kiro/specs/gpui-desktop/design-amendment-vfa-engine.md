# Design amendment: separate `vfa-engine` crate

Status: PROPOSED on 2026-12-12 by owner direction in a working session; pending
the owner's re-approval through the design gate. `design.md` is unchanged because
its bytes are pinned by the recorded design approval (`verify.py`). Until that
gate re-approves, this file records the divergence between `design.md` and the
code instead of rewriting the approved text.

## What it supersedes

For packaging only, these approved statements no longer describe the code:

- Overview: "Do not introduce … separately published engine crate".
- D1: the engine stays inside `vfa-tui` as a feature-gated library; Desktop
  depends on `vfa-tui = { path = "../vfa-tui", default-features = false }`;
  "release-plz and TUI package publication still operate on one published crate;
  no engine dependency must be published first".
- Decisions and Alternatives, "Engine packaging": the separate crate was a
  reviewed fallback only.

The owner's stated reason: Desktop must later publish to crates.io with loose
coupling. With the engine inside `vfa-tui`, whose library API carries no semver
promise and whose 0.0.x versions Cargo treats as exact, Desktop could only release
in lockstep with every TUI release.

## Proposed packaging

- `tools/vfa-engine` holds every presentation-free module with its tests,
  fixtures and shared contract cases. It has no terminal or windowing dependency.
  Opt-in feature `report-cache` builds the legacy CLI cache writer; only the
  `vfa-tui` terminal feature enables it, so Desktop never computes or writes it.
- `vfa-tui` keeps its crate name, location, default behavior, binary, flags and
  report producer (`vfa-tui` at its own version). It depends on `vfa-engine` by
  version and path and re-exports the engine modules under their previous paths.
- A Cargo workspace is rooted at `tools/vfa-tui/Cargo.toml`, not the repository
  root, with `vfa-engine` a sibling member via `package.workspace`. The TUI
  lockfile, target directory and CI paths stay where they were. Default members
  make the TUI's existing clippy, test and package dry-run cover both crates, and
  multi-package packaging lets the dry-run pass before the engine is published.
- release-plz publishes `vfa-engine` first (tag `vfa-engine-v<version>`, no
  GitHub Release), then `vfa-tui` as before.
- Desktop keeps its own toolchain, lockfile, CI and `publish = false`, and
  depends on `vfa-engine` with default features off. Publishing Desktop is a
  later step that needs `vfa-engine` on crates.io first.
- The operation journal's `producer` stamp becomes `vfa-engine/<version>`, which
  names the code that writes the journal. Stores only require a non-empty
  producer, so existing journals stay valid.

## Platform evidence this change adds, and what it does not

- Linux x64 CI as before, plus a macOS and Windows CI matrix that builds, lints
  and runs headless tests for the engine, the TUI and Desktop. That is compile and
  headless-test evidence (R12.5), not native acceptance.
- Still open: native acceptance (R12.1, R12.2), the Windows Job Object and
  structured launcher (task 2.3), Windows file identity and safe-root integrity
  verification, and Windows owner/ACL checks.

## To accept this amendment

The owner re-approves the design gate. The approved `design.md` text is then
updated to match, and the approval record and the task design hash are
refreshed in the same reviewed commit.
