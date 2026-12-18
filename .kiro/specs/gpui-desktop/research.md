# GPUI desktop evidence

Checked 2026-11-10. Repository baseline:
`6dda992a3dedd845731d795aaaed20d49346f57c`, on `feature/gpui-desktop-alpha`.
Facts below come from source inspection or primary documentation, not executed
native app tests. Requirements remain proposed until user approval.

## Upstream identity and constraints

- **Verified, upstream source:** the requested repository now presents GPUI Kit as
  the application dependency, composed over GPUI, a behavior foundation and the
  styled `gpui-component` layer. The optional JavaScript extension host is separate.
  This is not a request to install a coding-agent skill or embed a JS runtime.
  [Official repository](https://github.com/longbridge/gpui-kit).
- **Verified, release-source snapshot:** the
  [v0.9.1 manifest](https://github.com/longbridge/gpui-kit/blob/v0.9.1/Cargo.toml)
  declares the Kit family at `0.9.1` and pins matching `gpui-pre` snapshots to
  `=0.3.12`. The site installation page also presents `0.9.1`. An earlier README
  web snapshot showed `0.7`, and Context7 indexed `v0.8.0`: do not mix their APIs.
  Version `0.9.1` is a research candidate, not an installed dependency decision.
- **Updated at design phase:** the earlier commit lookup failure is resolved.
  The official release/commit pages identify `v0.9.1` at immutable commit
  [`39ab849a93b5f15507b969164d49891db8d5b470`](https://github.com/longbridge/gpui-kit/commit/39ab849a93b5f15507b969164d49891db8d5b470).
  Parent independently opened that source and the release manifest. Crate archive
  checksum and consumer lockfile/toolchain capture remain unresolved implementation
  gates. No toolchain, dependencies or system packages were installed in research.
- **Verified, documented development baseline:** upstream describes macOS 15+
  with Xcode tools; Windows 10+ with MSVC, Visual Studio C++/SDK and CMake; and an
  Ubuntu 24.04 setup needing a graphical X11/Wayland session and Vulkan driver.
  Its current locked graph needs Rust 1.92+. This does not establish our CPU
  support matrix or prove our app runs on those systems.
  [Installation](https://gpui-kit.com/docs/installation/).
- **Verified, API guidance:** initialization and window setup are supplied through
  Kit's re-exported APIs; Context7 `/longbridge/gpui-kit` corroborates that setup.
  Final design must verify signatures against the selected release, not paste
  mismatched examples. [Getting started](https://gpui-kit.com/docs/getting-started/).
- **Verified, accessibility limitation:** upstream explains that semantic-tree
  assertions cannot prove actual screen-reader announcements or visible focus;
  keyboard operation must also be implemented and checked.
  [Accessibility](https://gpui-kit.com/docs/accessibility/).
- **Verified, delivery distinction:** a compiled executable is not by itself a
  relocatable, dependency-complete or signed desktop distribution. Target-specific
  packaging and clean-machine checks are required.
  [Packaging](https://gpui-kit.com/docs/packaging/).
- **Verified, declared licensing:** upstream source/code examples use Apache-2.0;
  documentation has additional CC BY 4.0 terms, with third-party assets retaining
  their own terms. Do not assume icon/font redistribution follows the crate
  license. No upstream prose or illustrations are copied into this spec.
  [Repository licensing](https://github.com/longbridge/gpui-kit#license),
  [font guidance](https://gpui-kit.com/docs/fonts/).

No marketed frame-rate, scalability, production-readiness or accessibility claim
is adopted as evidence of this application's performance or support.

## Explicit Context7 MCP verification

The initial lookup used `resolve-library-id` for `gpui-kit`, returning
`/longbridge/gpui-kit` with an indexed `v0.8.0` version, followed by a setup query.
After the user's explicit Context7 request, three additional `query-docs` calls
covered platform/dependency constraints, UI-test boundaries and the asynchronous
runtime bridge. This section records retrieved evidence rather than treating a
library-ID match or an unreturned snippet as proof.

| Topic | Retrieved primary sources and cross-check | Requirements consequence |
| --- | --- | --- |
| Application dependency | Context7 points to upstream `AGENTS.md`/`CONTRIBUTING.md`: umbrella Kit dependency, exact matching GPUI snapshot; corroborated by the tagged manifest cited above | Keep R16.1 release/source/lockfile pinning; do not choose a release from the index label alone |
| Tokio versus GPUI executors | Context7 returns `website/docs/task.md` and `website/docs/image.md`; [task guide](https://gpui-kit.com/docs/task/) separates foreground/background work, while the [image example](https://gpui-kit.com/docs/image/) explicitly provides its own Tokio runtime | R9.9 requires runtime lifetime compatibility for existing Tokio services. Applying the upstream executor distinction to `vfa-tui`'s Tokio process/writer services is our inference, not an already tested bridge |
| UI test assertions | Context7 returns `crates/kit/TESTING.md`, the test reference and [testing guide](https://gpui-kit.com/docs/test/): metadata assertions do not prove application callbacks, pixels, OS clipboard/IME, packaged launch or AT behavior | R13.9 and revised evals require real interaction effects; native evidence remains separate |
| Renderer matrix drift | One Context7 snippet still names GPUI `0.3.8`. The live testing guide names `0.3.12`, reports macOS/Linux offscreen renderers and an explicit Windows pixel-test skip | R16.8–R16.9 require release-specific checks and native visual evidence where headless pixels are unavailable; this is not evidence that Windows native rendering is unsupported |
| Component-specific platform support | Context7 and the live [WebView guide](https://gpui-kit.com/docs/webview/) report experimental embedding with X11/XWayland requirements rather than native Wayland support | General GPUI Linux support cannot be inherited by every optional component. No embedded WebView is required by the proposed native catalog workflows; any such design choice needs a compatibility decision |

Context7 is retrieval, not compilation or native runtime proof. Attempted reads of
tag-specific test/WebView source pages returned browser cache misses, so those
sources are not claimed checked at an immutable release revision. The live guides
and retrieved `main` paths must be reconciled with the chosen source revision
before design relies on an exact API signature. No absence-of-snippet inference
is used to reject a documented capability.

## Existing repository facts

Paths and line ranges below refer to the baseline, not future extracted modules.

| Fact | Source evidence |
| --- | --- |
| Library exposes domain and terminal/application modules together and disclaims API stability | `tools/vfa-tui/src/lib.rs:3–25` |
| Terminal crates are unconditional dependencies; manifest declares Rust 1.75, not a measured locked-graph minimum | `tools/vfa-tui/Cargo.toml:1–6,22–44` |
| Catalog loading accumulates per-file errors, sorts entity IDs, and records hashes | `tools/vfa-tui/src/catalog/store.rs:47–62,77–141` |
| Invalid incremental reload keeps last valid data | `tools/vfa-tui/src/catalog/store.rs:144–160` |
| Search has reusable result/filter logic but no established benchmark | `tools/vfa-tui/src/search/fuzzy.rs:24–29,61–141` |
| Federation scanning, coverage, drift, dependency graphs and integrity services exist | `tools/vfa-tui/src/federation/scanner.rs:417,459`; `coverage.rs:108,221`; `drift.rs:114,182`; `dep_graph.rs:93,176–247`; `integrity.rs:93,122` in that directory |
| Policy evaluation and single-writer SQLite services exist | `tools/vfa-tui/src/policy/engine.rs:77–164`; `tools/vfa-tui/src/persistence/writer.rs:19–104` |
| Coverage, violations and audit TUI tabs currently receive empty data; settings falls through to overview | `tools/vfa-tui/src/app.rs:1144–1163` |
| Export defaults to dry-run; existing Node script remains authoritative | `tools/vfa-tui/src/models/export.rs:32–47,78–126` |
| Exporter dry-run currently lists selected names/counts, not per-path conflicts; destination expansion occurs afterward | `scripts/export-marketplace-agents.mjs:623–659` |
| Existing exporter documents residual symlink race exposure; preflight is not atomic write isolation | `scripts/export-marketplace-agents.mjs:275–285,663–708` |
| TUI validation runs existing npm scripts, not its separate DAG executor | `tools/vfa-tui/src/app.rs:691–702,732–770` |
| Headless reporting creates data directories/database and persists results | `tools/vfa-tui/src/headless/reporter.rs:399–416,502–506` |
| Existing roots require a VFA checkout; a desktop binary alone will not supply catalogs or scripts | `tools/vfa-tui/src/workspace/detect.rs:5–29`; `tools/vfa-tui/README.md:17–23` |
| Existing Windows path/argument support is incomplete | `tools/vfa-tui/src/paths.rs:73–120`; `tools/vfa-tui/src/security/validate.rs:5–8,31–41` |
| Unix cancellation targets process groups; other platforms kill only direct child | `tools/vfa-tui/src/subprocess/signal.rs:10–54` |
| Output is read as complete lines before truncation; full channels stop readers | `tools/vfa-tui/src/subprocess/executor.rs:60–119` |
| Existing Rust CI is Ubuntu-based; release matrix has Linux/macOS, no Windows | `.github/workflows/vfa-tui-ci.yml:32–76`; `.github/workflows/vfa-tui-release.yml:105–116` |
| Current writer drops individual SQL errors before flush acknowledgment; existing queue/flush success is not successful audit commit evidence | `tools/vfa-tui/src/persistence/writer.rs:199–230` |

**Inference:** shared engine reuse is credible, but directly depending on the whole
`vfa_tui::App` would couple the GUI to terminal behavior. A UI-independent shared
boundary needs design and tests; it does not exist merely because modules are
public. Reuse must preserve authoritative Node/Python logic rather than rewriting
it in Rust or a UI event handler.

## Proposed product decisions, not verified facts

1. Native desktop on Linux x86_64, macOS Apple Silicon and Windows x86_64; not a
   Windows-via-WSL substitute. Additional CPU targets need separate evidence.
2. Alpha uses an explicitly selected local VFA checkout and installed helper
   runtimes. Offline browsing does not require Node/Python or execute repo code.
   A self-contained bundled catalog/runtime product is a separate decision.
3. Include real backend capabilities, not just the currently populated TUI tabs:
   catalog, relationships/integrity, workspace coverage/drift/policy, gates,
   export preview/confirmation, audit and reports. Stage delivery without silently
   removing those requirements from the final feature.
4. No cloud operations, auto-updater, telemetry, web/mobile target, plugin runtime,
   background daemon or host configuration changes in this alpha.
5. Require native runtime and assistive-technology evidence per target; unsigned
   private alpha artifacts must be identified honestly. Public distribution and
   signing credentials require separate authorization.

The approval checkpoint covers these decisions and the exact acceptance criteria
in [requirements.md](requirements.md), not an unseen future implementation.

## Native acceptance host evaluation

Checked 2026-12-13 at `develop` `07badc2e`, after the owner proposed
[Docker-OSX](https://github.com/sickcodes/docker-osx) for macOS and the
[`microsoft/windows`](https://hub.docker.com/r/microsoft/windows) container image for
Windows as R12.1 acceptance hosts. Each fact was read from the cited primary source and
checked by an independent refuter. Runner manifests and image tags move, so re-read them
before relying on any version below. Task 8.2 holds the resulting plan.

| Fact | Status | Source evidence |
| --- | --- | --- |
| Docker-OSX runs macOS under QEMU and requires "a x86_64 kvm-capable host"; every documented invocation passes the KVM device | Documented | [README](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/README.md) |
| The Docker-OSX guest is Intel macOS: launch CPU models `Penryn` (default) and `Haswell-noTSX`, CPUID vendor `GenuineIntel`; no arm64 or Apple Silicon support is mentioned | Documented | [README](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/README.md); [Dockerfile](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/Dockerfile) |
| The Docker-OSX guest display is emulated (`-vga vmware`), "gpu acceleration" is listed under TODO, and its FAQ says "there is (currently) no way to provide GPU acceleration" | Documented | [Dockerfile](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/Dockerfile); [README](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/README.md); [FAQ](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/FAQ.md) |
| Its launch script defaults to `accel=kvm:tcg`, so a software-emulation fallback exists in source; the README does not document it, and its speed or viability is untested | Documented in source; viability unknown | [Dockerfile](https://raw.githubusercontent.com/sickcodes/Docker-OSX/master/Dockerfile) |
| Apple's macOS licence §2J forbids installing, using or running macOS "on any non-Apple-branded computer"; §2B(iii) allows up to two virtual instances only on an Apple-branded computer already running it; §3 allows leasing an Apple-branded Mac for continuous integration with a 24-hour minimum. The Tahoe 26 licence keeps this wording; the macOS 27 licence keeps §2J and adds "except as otherwise provided in writing, signed, or issued by an authorized representative of Apple" to §2B(iii) and §3. The Docker-OSX FAQ also describes running it in a Linux VM on an Intel Mac; that Apple-branded case was not evaluated | Documented | [macOS Sequoia SLA](https://www.apple.com/legal/sla/docs/macOSSequoia.pdf); [macOS Tahoe SLA](https://www.apple.com/legal/sla/docs/macOSTahoe.pdf); [macOS 27 SLA](https://www.apple.com/legal/sla/docs/macOS27.pdf) |
| Whether Metal works inside a macOS guest of Apple's Virtualization framework is not stated on the Apple pages read | Unknown | Not documented; needs a test |
| `microsoft/windows` is a Windows Server container base image, maintained only at build 10.0.17763 (ltsc2019); it needs a Windows container host and cannot run on a Linux host | Documented | [Docker Hub repository API](https://hub.docker.com/v2/repositories/microsoft/windows/); [version compatibility](https://learn.microsoft.com/en-us/virtualization/windowscontainers/deploy-containers/version-compatibility) |
| Process isolation requires matching host and image builds, with narrow documented exceptions; GPU acceleration needs process isolation and WDDM 2.5+ drivers, and is not supported under Hyper-V isolation | Documented | [version compatibility](https://learn.microsoft.com/en-us/virtualization/windowscontainers/deploy-containers/version-compatibility); [GPU acceleration](https://learn.microsoft.com/en-us/virtualization/windowscontainers/deploy-containers/gpu-acceleration) |
| Sources disagree on windows in containers: Microsoft Learn says "Containers don't support Graphic User Interface (GUI)"; a Microsoft Tech Community post says Windows-class images keep the UI APIs "for UI automation tests to work" while "the GUI is not present" | Conflicting; both say no desktop | [lift and shift](https://learn.microsoft.com/virtualization/windowscontainers/quick-start/lift-shift-to-containers); [base image guidance](https://techcommunity.microsoft.com/t5/containers/nano-server-x-server-core-x-server-which-base-image-is-the-right/ba-p/2835785) |
| GitHub's `windows-2025` label maps to the Windows Server 2025 with Visual Studio 2026 image (OS 10.0.26100) with Docker 29.7.2; the `macos-15` arm64 image manifest lists no Docker, Colima or QEMU | Documented; no Docker on macOS inferred from its absence | [Windows 2025 manifest](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-VS2026-Readme.md); [macOS 15 arm64 manifest](https://github.com/actions/runner-images/blob/main/images/macos/macos-15-arm64-Readme.md) |
| Whether either runner offers a window session with a usable GPU is not documented | Unknown | Needs the task 8.2 probe |
| The locked GPUI stack (`gpui-kit` 0.9.1 on `gpui-pre` 0.3.12; `gpui-fast` is in the lockfile only as an optional dependency that is never enabled) renders through Metal only on macOS (`gpui-pre-apple`: `metal_renderer.rs`, `shaders.metal`) and through Direct3D 11 with DirectComposition and DXGI on Windows. On Windows it walks the DXGI adapters in order, logs `Using GPU: <name>` for each one it tries, and keeps the first on which a Direct3D 11 device is created; it requests WARP only in its own tests | Source inspection of the locked crates | `tools/vfa-desktop/Cargo.lock`; [gpui-pre-apple 0.3.12](https://crates.io/crates/gpui-pre-apple/0.3.12); [gpui-pre-windows 0.3.12](https://crates.io/crates/gpui-pre-windows/0.3.12) (`src/directx_devices.rs`, `Cargo.toml` features) |
| Windows always lists the Microsoft Basic Render Driver, a software adapter flagged `DXGI_ADAPTER_FLAG_SOFTWARE`, so a Windows probe pass alone does not prove a GPU was used. `gpui-pre-windows` reports that flag as `is_software_emulated`, which `native_smoke` records as `gpu.software_emulated`; a host whose display driver is broken can expose a primary adapter with the same name and no flag | Documented; source inspection | [DXGI overview, enumerating adapters](https://learn.microsoft.com/windows/win32/direct3ddxgi/d3d10-graphics-programming-guide-dxgi#enumerating-adapters); `gpui-pre-windows` 0.3.12 `src/directx_renderer.rs`; `tools/vfa-desktop/tests/native_smoke.rs` |
| On macOS, `gpui-pre-macos` returns no GPU specs, so `native_smoke` evidence from a macOS host records `gpu` as `null` and cannot by itself show whether Metal ran on hardware or a paravirtualized device | Source inspection | `gpui-pre-macos` 0.3.12 `src/window.rs` (`gpu_specs`); `tools/vfa-desktop/tests/native_smoke.rs` |
| In a Linux x86_64 cloud container with no KVM or GPU device, `native_smoke --scenario bootstrap --backend x11` on Xvfb failed closed with the default Vulkan loader paths, which reach only i386 Mesa drivers: "Failed to create surface for any enabled backend", evidence outcome `FAIL`, observation `null` | Observed locally; evidence not committed | Local run on 2026-12-13 |
| In the same container, with the preinstalled 64-bit lavapipe driver registered through `VK_ICD_FILENAMES` and nothing installed, the same run passed: outcome `PASS`, compositor X11, 6 painted quads, device `llvmpipe (LLVM 20.1.2, 256 bits)`, `software_emulated: true`. This is software rendering on a virtual display: pre-acceptance evidence, not R12.1 native acceptance | Observed locally; evidence not committed | Local run on 2026-12-13 |

**Inference:** neither proposed image can produce R12.1 evidence. Docker-OSX cannot run
on the hosted `macos-15` runner, breaches §2J on any non-Apple-branded host, and provides
neither `aarch64-apple-darwin` nor Metal. A Windows container provides no desktop for the
`native_smoke` window. The licensed routes are an owned or leased Apple Silicon Mac
running macOS 15+, and a licensed Windows 10+ x64 machine. Hosted `macos-15` and
`windows-2025` runners are untested candidates: only the probe can show whether they
open a window, and its evidence must be read with the GPU caveats above (`gpu` is `null`
on macOS; check `gpu.software_render` on Windows, which `native_smoke` sets for the
software flag or the Microsoft Basic Render Driver name). The repository's local Docker-OSX
sandbox (`tools/vfa-desktop/dev/macos/README.md`) documents a Docker Desktop WSL host,
which is not Apple-branded; whether to keep, caveat or retire it is an owner decision.
