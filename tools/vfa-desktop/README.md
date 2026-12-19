# VFA Desktop bootstrap

Task 1.4 adds the native GPUI Kit foundation, not the finished catalog application.
The normal bootstrap does not yet expose catalog workflows or trusted execution.
The approved Linux-only task 1.5 preparation adds `engine_bridge`: bounded report
subscriptions deliver existing engine outcomes to weak GPUI entities. It does not
complete application lifecycle, process admission or the cross-platform task.
Kit owns the window's Root; the application supplies its content and bundled Assets.

Desktop depends on the presentation-free [`vfa-engine`](../vfa-engine/README.md) crate by
path (`default-features = false`), not on `vfa-tui`. It stays `publish = false` until
its publication prerequisites, including `vfa-engine` 0.1.0 on crates.io, are met. CI compiles it and runs its headless tests on Linux x64
(`gpui-desktop-ci.yml`) and macOS, and only compiles the tests on Windows
(`cross-platform-ci.yml`); that is compile and headless-test evidence, not native acceptance.
`native-runner-probe.yml` runs `native_smoke --scenario bootstrap` on the `macos-15` and
`windows-2025` runners as non-blocking probes whose results are probe evidence, not native
acceptance. Its process-isolated `windows/server:ltsc2025` container job, which has no
desktop and cannot open a window, runs only on manual dispatch.
Its macOS child writes the observation before it quits, because `cx.quit()` ends in
`-[NSApplication terminate:]`, which exits inside the event loop; the record carries
`quit_requested` in place of `event_loop_returned`. `gpu.software_render` is true for
the software flag or the Microsoft Basic Render Driver (WARP), and only a `false`
value counts toward GPU rendering.

## Build and test

Use the compiler pinned in `rust-toolchain.toml`. From the repository root:

```bash
manifest=tools/vfa-desktop/Cargo.toml
compiler=$(python3 -c 'import pathlib,sys,tomllib; print(tomllib.loads(pathlib.Path(sys.argv[1]).with_name("rust-toolchain.toml").read_text())["toolchain"]["channel"])' "$manifest")
cargo "+$compiler" fmt --manifest-path "$manifest" --check
cargo "+$compiler" check --manifest-path "$manifest" --locked --all-targets
cargo "+$compiler" clippy --manifest-path "$manifest" --locked --all-targets -- -D warnings
cargo "+$compiler" clippy --manifest-path "$manifest" --locked --test native_smoke -- -D warnings
cargo "+$compiler" test --manifest-path "$manifest" --locked
cargo "+$compiler" run --manifest-path "$manifest" --locked
```

`native_smoke` is `test = false`, which `--all-targets` skips, so the second
clippy command lints it by name without running it.

An already installed alias can be used only when the provenance grader verifies
its actual compiler bits against the numeric pin. For example, a `stable` alias
is acceptable only if that check passes; it must not permit future compiler drift.

```bash
python3 tools/vfa-desktop/tests/check_bootstrap.py \
  --manifest-path "$manifest" --toolchain stable --self-test
```

The checker proves pins, cached source/archive identity, declared targets and the
normal feature graph. It does not prove compilation, interaction or native launch.
The lockfile can contain unselected optional packages; only normal graph reachability
determines whether Fast, WebView, shell or test support leaked into production.

On Linux the native backend needs development libraries/build tools and a working
Vulkan driver plus an actual X11/Wayland session. Missing prerequisites fail, not
skip. Do not install system packages without explicit authorization. Windows needs
the MSVC toolchain and SDK; macOS needs its native Apple Silicon/Xcode environment.

## Explicit native bootstrap

Select an evidence directory yourself; the application does not embed a checkout,
user-home, skill or evidence path. Native paths may contain spaces and Unicode.

```bash
evidence_dir=$(mktemp -d)
cargo "+$compiler" test --manifest-path "$manifest" --locked --test native_smoke -- \
  --scenario bootstrap --backend wayland --evidence-dir "$evidence_dir"
```

Backends are `x11`, `wayland`, `macos` (ARM64), and `windows` (x64 MSVC), selected
on their actual native hosts. The explicit test is excluded from ordinary test
runs. It re-executes on a child process's main thread, requires the actual native
window handle to match, observes a nonempty scene across a native draw/present
turn and bounded event-loop exit, then writes build-bound evidence and a log.
It disables the other Linux selector in the child instead of silently accepting
XWayland. Unknown scenarios/backends, missing renderer/session, timeouts and file
errors fail. Existing evidence is never overwritten.

For the foreground round trip, replace `--scenario bootstrap` with
`--scenario bridge` and choose `x11` or `wayland` on Linux, or `windows` on
Windows. macOS is excluded: its event loop exits inside `cx.quit()`, and this
scenario writes its evidence after the loop returns. This probe uses the repository's
read-only report fixtures, observes foreground delivery and waits for runtime
shutdown plus a real off-UI host join before removing its window. It does not
wire user-facing report controls into the normal bootstrap.

This is not pixel/compositor-display, AT, clipboard, IME, packaging or the later
runtime/process admission proof. The pinned implementation executes frame callbacks
before drawing despite its API comment, so the probe deliberately waits through
an intervening native draw turn. With `--scenario bootstrap`, Linux requires
reported renderer/GPU information; Windows reports it too (adapter name, driver
and software flag), and that scenario records it without requiring it; macOS
does not report it, and it is not fabricated there. `--scenario bridge` instead
requires reported GPU information on every backend it runs on (`x11`, `wayland`
and `windows`) and records no GPU field.

See `provenance/toolkit.json` for exact crate/source identities and facility limits,
and the active task eval under the repository's GPUI spec directory for actual
results. Unexecuted host capabilities remain UNVERIFIED.

## Optional local macOS sandbox

See [the Intel Docker-OSX sandbox](dev/macos/README.md) for an optional local
CLI/build environment. It requires KVM and does not provide ARM64/Metal evidence
or replace any native acceptance gate.
