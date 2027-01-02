# VFA Desktop bootstrap

Task 1.4 adds the native GPUI Kit foundation, not the finished catalog application.
The normal entry point now opens the shell with an explicit checkout picker, the
catalog lists and details, search, provider and harness filters, and manual and
automatic refresh. This is scoped Windows preparation of tasks 6.1 to 6.3, which
stay unchecked. A second surface, Validation, runs the checkout's gates through the
engine (task 6.6, see "Profile and validation runs" below). There is no export yet.
The approved Linux-only task 1.5 preparation adds `engine_bridge`: bounded report
subscriptions deliver existing engine outcomes to weak GPUI entities. It does not
complete application lifecycle or the cross-platform task; native process
admission is probed on Windows only (see below).
Kit owns the window's Root; the application supplies its content and bundled Assets.

Desktop depends on the presentation-free [`vfa-engine`](../vfa-engine/README.md) crate by
path (`default-features = false`), not on `vfa-tui`. It stays `publish = false` until
its publication prerequisites, including `vfa-engine` 0.1.0 on crates.io, are met. CI compiles it and runs its headless tests on Linux x64
(`gpui-desktop-ci.yml`), macOS and Windows (`cross-platform-ci.yml`); that is compile and
headless-test evidence, not native acceptance.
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
clippy command lints it by name without running it. The `performance` target
(see "Performance measurement" below) is `test = false` too. CI lints it by name:
the Linux job (`gpui-desktop-ci.yml`) lints it without its Windows-only code and
the Windows job (`cross-platform-ci.yml`) lints it with that code. macOS does not
lint it. No job runs it, so this is lint evidence, not a measurement. Lint it
locally after changing it:

```bash
cargo "+$compiler" clippy --manifest-path "$manifest" --locked --test performance -- -D warnings
```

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

`tests/startup.rs`, part of the ordinary test run, checks the application binary's
startup diagnostic (R12.4). On Linux and FreeBSD no display server is named. On
Windows the test starts `vfa-desktop.exe` on an unnamed, non-interactive window
station it creates itself, without administrator rights. The process must exit with
code 1 within 30 s and say on stderr that it cannot open the window and that it
"needs an interactive Windows desktop session with a working display", and no window of
it may be seen on the test's own desktop. The test shows no window. A control, the same
launch on the test's own desktop, opened a window and reported no such failure when it
was run during development; it is not part of the test, because that window is real and
can take the focus. If Windows refuses the station the test writes a `SKIP` line to the
process's real stderr and still counts as passed. The sentence of guidance is added to
every window-open failure on Windows and is tested for this cause only. A failure to
create the DirectX devices is not covered: GPUI panics there before the Desktop can
report anything. macOS has no such test.

## Profile and validation runs

When it starts, the Desktop opens its private profile and the operations journal in
it (design D8), on the thread that owns the engine host, before the window opens. The
profile is `vanguard-frontier-agentic/desktop` under the per-user data directory: an
absolute `XDG_DATA_HOME` or `$HOME/.local/share` on Linux, Application Support on
macOS and the local AppData directory on Windows. `vfa-desktop --profile <full path>`
opens that directory instead. Any other argument is refused with a usage line, and
nothing is opened.

When the profile cannot be opened, the Desktop starts without a journal: the catalog
works as before, and the Validation surface says why and starts nothing. That covers
a relative `--profile` path, a profile another running Desktop owns, and a journal
that cannot be read. Nothing falls back to another directory.

The Validation surface lists the gates the checkout defines (`gates.toml`, or the
`validate:*` scripts of `package.json`) and the full validation. It reads them each
time it is shown and after a refresh, not while `gates.toml` is being edited. Choosing one plans a
run and asks the engine to review its next step. The engine's trust question is shown
with its files, programs and declared effects, a long one in parts; "Trust this step" records the answer
and starts nothing. Only "Run" starts a step, and each later step of the same run
needs its own review and its own Run. A running step can be cancelled. While it runs,
another checkout cannot be loaded, and closing the window asks whether to wait for the
step or to cancel it; the window closes after the engine has reported the step's end
and its record is saved.
If the engine gives no answer for the step, or the record is not saved, the same
question offers to close without it.
A quit that does not go through the window's close (the Dock or the application menu on
macOS) cannot be refused with this GPUI version: no choice is shown there, the running
step is asked to stop, and the Desktop waits at most five seconds for its end.

The engine looks for `node` on the `PATH` of the Desktop process and nowhere else, and
the Desktop has no setting for another place yet. A Desktop started from Finder, the
Dock or a desktop launcher often has a `PATH` without the directory of a Homebrew or
nvm installation; every step is then refused with the engine's "not found" message.
Start the Desktop from a shell whose `PATH` has `node` until a setting exists.

What the surface shows is the engine's own report: the status word, the exit code,
whether cancellation was asked for, whether the cleanup of child processes is
verified, and how much output was lost. Whether the step's record is saved is a
separate line. The output pane keeps the last 200 lines the engine delivered and says
how many earlier lines it no longer shows; while you read further up, the lines stay
still and newer ones wait at the end. When lines came too fast to be kept, it says so
after the step. The engine has already replaced the secrets
whose form it knows; others can remain.

The tests in `tests/ui/jobs.rs` run real `npm` scripts in a temporary checkout through
a real engine host whose journal is in a temporary profile. They need `node` and `npm`
on `PATH`. Every test that starts the shipped binary passes `--profile` with a
temporary directory, so no test opens the profile of whoever runs it. This is
headless evidence on the platform that ran it, not native acceptance.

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

For native process admission (task 2.6), use `--scenario admission --backend windows`
on a Windows x64 MSVC desktop session. Every other backend fails closed with "not
implemented on the `<backend>` target": macOS and Linux native admission remain
DEFERRED/UNVERIFIED, not skipped as passing. In one real bootstrap window the child
drives `EngineBridge` on persistent engine hosts with the engine's process helper,
compiled by the parent before the child's 30 s budget starts and named to the child,
which compiles nothing. In order, it checks:

- a Wait shutdown requested while a root is running, after its output reported
  `waiting`, leaves the `ShutdownTicket` pending until the probe creates the root's
  release file in a fresh working directory; the root then delivers
  `Exited{code: Some(0)}` without a cancel, reaped, its wait observed and its
  descendant cleanup verified, and the outcome is already retained when the ticket
  resolves;
- on a second host, a timeout delivers `Stopped{Timeout}` no earlier than the
  configured timeout, with the root reaped, its wait observed and descendant cleanup
  verified, and an operation queued behind it and cancelled before launch delivers
  `CancelledBeforeStart` and no output streams;
- on that same host, an executable that is missing: a path that never existed is
  refused before it reaches the bridge, and a copy of the helper deleted after it was
  admitted delivers `LaunchFailed` without process facts or streams, and without the
  marker file the copy would have written. The host then serves the next two steps;
- a root that exits on its own while its descendant, which does not hold the output
  pipes, would live for another 30 s: the child opens both processes and sees both
  alive before it creates the root's release file, and the outcome is
  `Exited{code: Some(0)}`, reaped, with descendant cleanup verified, within 10 s. At
  delivery the operating system reports both ended, the root with exit code 0 and the
  descendant with the engine's job-stop code, so it was stopped, not waited out;
- a live root whose output shows its unjoined descendant started, then a Cancel
  shutdown while it is running, delivers `Stopped{Requested}` with the root reaped,
  its wait observed and the descendant cleanup verified, within 10 s of the cancel
  (R14.4);
- each host joins off the UI thread, and only then does one native frame turn with a
  nonempty scene and reported GPU information close the window.

The parent then runs a second child, with its own 30 s budget and its own window,
inside a job the parent owns. Every job the engine makes is then nested in an inherited
one: that follows from the parent job's no-breakaway limit and is not observed per
process. That child waits at a gate until it is in the job. All the steps above must pass
again. The parent itself asks whether the child is in its job (no before the
assignment, yes at the gate) and counts the job's live processes: only the child at
the gate, at least one more at some point during the run, and none within 5 s after
the child ended. That last count does not test the engine's own cleanup: the child's
exit closes the engine's kill-on-close jobs, which also empties them. The per-step
flags and the operating system's exit code for the descendant of the root that exits
first carry that evidence. Each child also records whether it is in any job at all. That answer
does not tell the two runs apart when an ambient job surrounds the test, as it did on
the reference host.

Each outcome is observed through the bridge's own foreground delivery, never a sleep.
The child records facts per step (terminal, flags, supervisor I/O and protocol
errors, and fractional milliseconds on one monotonic clock) and the parent alone
decides PASS. `CleanupUnverified`, any I/O or protocol error, a missing outcome, a
wrong order, a timeout or a wrong backend fail it, and the parent checks the child's
times against its own wall clock. The terminals, `cancellation_requested` and the
gap between the timeout step and the step before it are evidence of engine
behavior. The in-step order checks mostly guard the probe's own sequence: each
later time is read later on the same clock, so they catch a probe that issues a
request too early, not an engine fault. A recorded phase is read just before its
request, not when the request lands. A step's elapsed time runs from its start
call, so it includes queueing and launch. The evidence is self-reported by the
child: the parent rejects impossible values but cannot detect plausible fabricated
ones. The flags are the engine's own cleanup verdicts. There is no independent
operating-system process census of the first run; in the second, the parent's count is
sampled about every 20 ms and does not say which processes it counted. "Missing
prerequisites" in check C5 is covered here only for a missing executable. A missing
desktop session is not produced by this scenario; `tests/startup.rs` covers its startup
diagnostic on Windows. A missing renderer or toolchain is not produced, because that
would need a change to the system.

For native worker shutdown (task 4.7), use `--scenario worker_shutdown --backend
windows`. Every other backend fails closed in the same way: macOS and Linux native
worker shutdown remain DEFERRED/UNVERIFIED. Before the window opens, the child
creates a temporary profile and commits one probe's evidence through a real
evidence controller. It then gives that controller to a persistent engine host.
In one real bootstrap window, through `EngineBridge`, it checks:

- a real report scan, cancelled from the foreground once its phase left the queue,
  delivers `CancelledWhileRunning` as the engine's retained outcome;
- the profile is busy before a Wait shutdown, the acknowledgment is success, and
  at the acknowledgment the profile reacquires and the committed evidence reopens
  unchanged;
- the host joins off the UI thread before one native frame closes the window.

The public API cannot hold a scan running, so a scan that finishes before the
cancel lands fails the run rather than passing. A host that closed its evidence
only after acknowledging can still pass here: its thread releases the profile
before the foreground reacquires it. The engine's own unit tests catch that
order. The evidence is self-reported by the child, as for admission.

For the shell (task 6.1), use `--scenario shell` with `x11` or `wayland` on
Linux, or `windows` on Windows; macOS is excluded for the same reason as the
bridge. The child opens the real shell with a saved checkout built from the
engine's read-only catalog fixture under a path with spaces and non-ASCII text.
It records that the shared engine loaded it off the foreground as `CURRENT` at
its canonical path, then that a missing checkout is `UNAVAILABLE` while the
loaded context stays, before one native frame closes the window. The parent
judges those facts. Keyboard, pointer, the native folder dialog, AT and 200%
scale are not driven natively here; the headless `ui` tests drive keyboard and
pointer through Kit's harness, which is not native evidence.

For the catalog (task 6.3), use `--scenario catalog` with the same backends
as the shell. The child opens the real shell on a copy of that fixture with
one more agent. In the real window it types queries (`gamma`, `ga`, `東京`),
keeps `ga` while choosing a provider and a harness with the selects' keys,
and runs 21 rounds that type `g`, then `amma`, around a refresh in three
fixed orders on the real multi-threaded executors. Four of those rounds add
or remove an agent first. It then clicks Refresh after a catalog change and
after breaking a file. The parent fails the run when a shown list differs
from a second, independent engine session's result for the filters shown,
when `ga` is not in the engine's ranked order, when an edited round does not
advance the revision, when a refresh loses the selection, or when the broken
file is not `STALE` and named. The oracle shares the engine's matcher and
ranker; it checks the Desktop's path from the field to the list. Input is
GPUI-level dispatch into the native window's own dispatch tree, not OS input.
Do not use the keyboard or mouse during the run: real OS input also reaches
the window. AT, IME, 200% scale and pixels are not observed; the window's
scale factor and appearance are recorded, not judged.

For automatic refresh (task 6.3), use `--scenario catalog_watch --backend
windows`; every other backend fails closed, and macOS and Linux native file
notification remain DEFERRED/UNVERIFIED. The child opens the real shell with a
persistent engine host that watches the loaded checkout. With no click on
Refresh, a real file write must show the new agent, match the engine and keep
the selection, and a broken file must show Skills as `STALE`. A Wait shutdown
must then end the source feed with `Idle` before the host joins off the UI
thread. Each wait is bounded at 10 s, which is not an R14 measurement: the
recorded times from the write to the new revision (516 to 538 ms over 21
runs on 2026-12-22) mostly restate the watcher's 500 ms debounce. Windows refuses to rename the
checkout root while it is watched; the owner accepted that, and the run records
it without judging it. The one selection click is GPUI-level dispatch, not OS
input.

For accessibility on Windows (owner remediation on task 6.3), use
`--scenario a11y --backend windows`; it runs on no other backend. The child
opens the shell, types a checkout path with Enter through GPUI dispatch,
selects an entry and holds its window. The parent then reads the window's
UI Automation tree with the in-box Windows PowerShell and
`tests/uia_probe.ps1`. The reader is read-only: it sends no input and
changes no focus, clipboard or foreground. It starts from the window handle
the child reported. It checks the process ID, parent process, executable,
handle and title, and aborts on any mismatch. The parent judges the control
types, names and selected states. It judges keyboard focus on the path field
whenever GPUI reports the window active before and after the read; when it
does not, the result lists that check under `not_judged`. UIA focus on any
other element fails wherever the window is. The reader also says whether
the window it reads is the OS foreground window, before and after the read:
it compares `GetForegroundWindow` with the handle being read and keeps only
the yes or no (the owner allowed that read on 2026-12-22). The answer is
recorded beside the focus check and does not excuse it; a focus failure in
the background says so. The harness never brings the window forward. On the
reference host on 2026-12-22, all ten unmutated runs with the answer "no"
had no UIA focus and failed this check, and all eleven with "yes" had it on
the path field. That is a correlation, not an established cause.
Every scenario's
result carries `not_judged`, but only this conditional focus check can appear
in it; facts a scenario always records without judging are not listed there.
The script is sent
without its comment lines, and a script too long for a Windows command line
is refused. It also reads the window's class icon on the same validated handle
(`tests/uia_icon_reader.cs`) and judges that its pixels equal the image of
the same size in icon resource 1 of the application binary Cargo built,
mapped as a data file. The small class icon must exist and be at least 16 px
on each side. Its pixels are compared too, and that result is recorded, not
judged: on the reference host at 150% the pixels of the 24 px small icon
of this test binary's window equal the 48 px image scaled with `CopyImage`,
not the 24 px image in the resource (the window of `vfa-desktop.exe` carries
the 24 px image itself; see `app_launch` below, and why the two differ is
not known). Checkout paths
are redacted. This is UIA tree evidence, not keyboard or screen-reader
acceptance (R13.7).

For screenshots on Windows, use `--scenario screenshots --backend windows`;
every other backend fails closed, which is not a PASS. The child starts an
engine host, as the application does, and opens the real shell in windows
shown without activation. A view with a checkout is drawn only once its line
says "Automatic refresh: on". It draws four views: an
empty start, the catalog's Agents with one agent selected, a search text with
a provider chosen, and a 640x400 window whose list and details stack. The
others are 1280x800 logical. Each frame is captured in process by GPUI's
`Window::render_to_image`, which draws the scene to the window's own D3D11
target and reads it back without presenting it. Nothing reads the screen, and
the run sends no OS input and uses neither the clipboard nor the foreground.
After the last view the host is stopped (Wait) and joined off the UI thread.
Before an image is written, every element whose label, value or painted text
holds the checkout, temporary or home directory or the user name is covered
with a dark fill in an orange border. `checkout-path` and `context-identity`
must be among them whenever a checkout is loaded, or that image is not
written. The scenario then checks that every pixel inside each box belongs to
the mask, and that the PNG bytes hold none of those strings. Images wider than
1600 px are downscaled to 1600 px. The sidebar mark is cropped at device scale
and compared with `static/img/favicon.svg` drawn by resvg at the same size.
The comparison allows a mean RGB difference of 9 and 3% of pixels off by
more than 64, within 2 px of the computed position. Neither an empty stretch
of the sidebar nor the mark drawn without its chevron may match. The parent re-reads each image and checks its digest
and bytes, and only after a PASS copies the images to `VFA_SCREENSHOT_DIR`,
resolved against the repository root:

```bash
VFA_SCREENSHOT_DIR=static/img/desktop cargo "+$compiler" test \
  --manifest-path "$manifest" --locked --test native_smoke -- \
  --scenario screenshots --backend windows --evidence-dir "$evidence_dir"
```

The images show GPUI's drawn frame, not what the compositor displayed, the
window frame or the taskbar. They are drawn in the Light theme whatever the OS
appearance is: Kit's `init` sets Light, and only the application's own
`vfa_desktop::init`, which `run()` calls, follows the OS (`src/lib.rs`). The
child also calls `vfa_desktop::apply_light_contrast`, as that `init` does, so
the images show the application's Light colours, not Kit's stock ones.

For the two theme modes on Windows, use `--scenario appearance --backend
windows`; every other backend fails closed. The child calls
`vfa_desktop::init`, the function `run()` calls at startup, and records the
theme mode before any window opens; it must be the OS appearance's. It then
opens the loaded shell in one window shown without activation and captures it
twice in process with `Window::render_to_image`: first in the mode taken from
the OS, then in the other mode through `Theme::change`. Finally it opens and
closes a second bootstrap window without focus. GPUI reports the appearance
of each window it opens to that window's observers, which runs the
application's appearance observer, so the first window must return to the OS
mode. Each pass is judged on the theme mode, the luminance of an empty stretch
of the drawn sidebar, the masks and the sidebar mark, with the tolerances of
the `screenshots` scenario; the observer step is judged on the mode and the
sidebar only. Last, with the Dark theme drawn (set in process on a Light host),
Tab dispatched through GPUI moves the focus to Choose folder and then, with a
search text in use, to Clear filters. The parent judges that each has the
focus, that the frame is Dark, and that the theme's ring colour is drawn at
the middle of the button's left and top edges. The same pixels are read before
those Tab presses, and the parent judges that the button was then at rest (no
focus, no pointer over it) and that they do not show the ring colour. The
pixels either side of that line are recorded, not judged. The two images stay in the evidence directory and are not
published. Limits: `run()` itself, its call to `init` and the shipped process
are not exercised; the second pass is an in-process override, so an OS set to
the other appearance is not observed: on a Dark host a mode fixed to Dark
would pass here (a headless test in `tests/ui/theme.rs` rejects it), and on a
Light host a mode fixed to Light would pass both here and in that headless
test, whose platform always reports Light; no live
OS change and no OS notification of one is observed; text contrast, hover and
the focus rings of other controls are not judged; and it is GPUI's own frame, not the compositor's
output. It is not R13.8 acceptance.

The Light theme is Kit's with two colours darkened by
`vfa_desktop::apply_light_contrast`, which `init` calls (owner decision,
2026-12-22): the focus ring is `#737373` and muted text is `#656565`. With
Kit's values, four pairs the shell paints were below their WCAG 2.x bound in
Light: muted text in the context bar (3.76:1, 4.5:1 needed), and the focus
ring on the window background (2.52:1), in the context bar (2.00:1) and on a
selected tab (1.70:1), each with 3:1 needed. They are now 4.63:1, 4.74:1,
3.76:1 and 3.20:1. Dark is Kit's own. `tests/ui/theme.rs` computes every
listed pair from the theme's colours in Light, Dark and Light again, with no
exception, and checks that the change touches nothing else. That is colour
arithmetic, not drawn pixels: a 1 px ring at a fractional display scale is
not measured. Around a focused control Kit also draws a 3 px band in the ring
colour at half opacity, which is below 3:1 in both modes (about 1.96:1 on the
window background in Light and 1.87:1 in Dark). It was the only focus
indicator of the two buttons without a visible border (Choose folder, Clear
filters). By owner decision (2026-12-22) each now carries a 1 px border that
is not seen at rest and takes the ring colour on focus: 3.19:1 at its weakest
by colour arithmetic (the ring on the context bar in Dark). The `screenshots`
scenario reads those edges in the drawn frame in Light, and the `appearance`
scenario in Dark, each at rest and then focused: the ring colour must be absent
at rest and present on focus. Whether a line of one
device pixel is thick enough is not judged. Every test and scenario
that starts from `gpui_kit::init` without that call draws Kit's stock Light.

For reflow with real fonts on Windows, use `--scenario reflow --backend
windows`; every other backend fails closed. The child opens the loaded shell,
with a long checkout path and one agent selected, in real windows shown
without activation at the host's own display scale, laid out with GPUI's
DirectWrite text metrics. It judges four layouts: 1280x800 logical at the
default text size, 1280x800 with the rem size doubled in process, 640x400
(what a 200% UI scale leaves of 1280x800), and 860x360, a short side-by-side
layout that is not a 200% geometry. Every control `tests/ui/scale.rs` calls
critical must be wholly inside its region, or be brought there by
GPUI-dispatched wheel events on the main area, and be usable by kind: fields
at least 120 px wide, buttons at their intrinsic width, the list and details
at least 160x96 px. Both targets use the same predicates, from
`tests/support/reachability.rs`. A button's intrinsic width is the width it
has in two wider real windows, which must agree. The child decides
reachability; the parent judges each window's viewport, rem size and display
scale, that every critical control was judged once, that each recorded
rectangle lies inside its region, the wheel guards and a click on one list
row. The sidebar's product name is judged too, though it is not a critical
control. Its box must lie inside the sidebar. The raw frame between the
sidebar's edge and the main area's content must be one colour over the
name's height, so no text is painted past the edge. Each of its two words
has a box of its own, which must lie inside the name's box and be as wide as
the word shaped in the theme's font, and at most 2 px wider. At the default
text size the name must be on one line beside the mark and as wide as the
whole name shaped the same way. At doubled text it must be below the mark,
with one word above the other from the same left edge (owner decision,
2026-12-22: the name wraps onto two lines and is not cut). The sidebar mark's
pixels are compared in every layout, as in the `screenshots` scenario, with
tolerances measured at 150% that may not hold at another display scale. One
masked image per layout stays in the evidence directory and is not
published. Limits: only the Agents view with a loaded checkout is judged, not
the start without a checkout or the other collections, which only the
headless tests cover in part; the reference host runs at 150%, not 200%;
doubled text is
a rem override, not the Windows text-size setting or a DPI change; the facts
are GPUI's own layout and frame, not the compositor's output; controls other
than the one row are shown to be reachable, not operated; a button cut to the
same width at every window size is not noticed; a control partly clipped by a
container nested inside the main area is not noticed; overlap and
overpainting are not judged, except for the sidebar's name as described; the
drawn words of that name are not read, a word cut by less than half a pixel
is not noticed, and no text size between the default and the doubled one is
judged. With this font the name's first word has about 3 px to spare at
doubled text, so a slightly larger text size would cut it. It is not
R13.6 acceptance.

`--scenario app_launch --backend windows` is the only scenario that starts
the application binary itself; every other scenario's child builds its own
application inside the test binary. The harness starts the `vfa-desktop.exe`
Cargo built for the test (debug profile, not a package), with no arguments,
in an unrelated empty temporary directory. A read-only Windows PowerShell
reader, already waiting, finds the window by the launched process ID,
validates the process ID, parent process, executable, window handle and
title, and aborts on any mismatch. The run is judged on:

- the names and enabled state of the empty start's controls, and no catalog
  shown;
- the window's large class icon, equal to icon resource 1 of the same binary,
  and a small class icon of at least 16 px (its pixels are recorded, not
  judged: on the reference host at 150% they equal the binary's 24 px image,
  unlike the `a11y` child's window);
- all nine icon images stored in the binary, each equal to `brand/vfa.ico` at
  its size (colour and mask, compared in memory);
- the process running until the harness kills it, then ending and leaving no
  window.

Whether UI Automation reported keyboard focus, and whether the window was
the OS foreground window before and after the read, are recorded, not judged.
The time from just before the start to the first poll that held the whole
empty start is recorded, not judged: an upper bound for a debug build, not an
R14.2 measurement. The harness sends no input and no window message of its own
(UI Automation itself asks the window for its accessibility provider), but the
launched window activates like any application launch, so leave the keyboard
and mouse alone during the run. It does not show the theme or pixels of that
window, whether the engine host started, the loading of a checkout, or the
application's own shutdown (the end is a kill). It is UI Automation tree
evidence only, not keyboard or screen-reader acceptance (R13.7), and not a
packaged launch (V10).

This is not pixel/compositor-display, AT, clipboard, IME, packaging or full
application shutdown proof. The pinned implementation executes frame callbacks
before drawing despite its API comment, so the probe deliberately waits through
an intervening native draw turn. With `--scenario bootstrap`, Linux requires
reported renderer/GPU information; Windows reports it too (adapter name, driver
and software flag), and that scenario records it without requiring it; macOS
does not report it, and it is not fabricated there. `--scenario bridge` and
`--scenario admission` and `--scenario worker_shutdown` instead require reported GPU
information on every backend they run on (`x11`, `wayland` and `windows` for the
bridge, `windows` for admission and worker shutdown) and record it.

## Performance measurement

Windows x64 only, and a measurement, not performance acceptance.
`tests/performance.rs` generates the fixed 10,000-entity corpus of R14
(`tests/fixtures/performance/generator.rs`), checks it against the committed
hashes (`hashes.json`), and measures startup (R14.2) and search (R14.3) in a
real window. It is a separate target that `cargo test` does not run. CI lints it
by name on Linux and, with its Windows-only code, on Windows. No CI job runs it,
so CI gives lint evidence, not a measurement.

```bash
cargo "+$compiler" test --release --manifest-path "$manifest" --locked --test performance -- \
  --scenario fixture --backend windows --evidence-dir "$evidence_dir"
```

Use `--scenario startup` or `--scenario search` for the timed runs. `fixture`
opens no window: it checks the corpus and that tampered inputs are refused.
`startup` makes 3 untimed and 20 timed launches of a child of the harness and
stops the clock when the parent reads the child's signal that a drawn frame
shows the loaded Agents list (polled every 2 ms, so a sample is an upper
bound on that event). `search` makes one untimed pass over the 100 entries of
`search-corpus.json`, then submits them at one per second. Each run writes
one JSON record. A completed timed run's record holds every raw sample, the
nearest-rank p95 and the report of R14.1; a `fixture` record has the report
but no timing, and a run stopped by an error records only that error. Only a
release build gets a timing verdict: a `startup` or `search` run of a debug
build ends UNJUDGED at best and exits 1 (`fixture` has no timing and can pass
in debug). A run with any failed check is not judged either, and its numbers
stay in the record as data. `navigation` (R14.5) and every other backend are
refused. Close other work first: reported runs made while other builds ran on
the host varied several-fold, and a record does not capture the host's load.
If
`generator.rs` changes, `hashes.json` must change with it; the harness
refuses a mismatch before any timing.

Main limits (each record's `limits` and `method` fields hold the full text):

- Search covers the Agents collection only. The harness makes no network
  request, but the absence of network use is not observed. The child reports
  its own facts, which the parent judges.
- The timed child is the harness, not `vfa-desktop.exe`: the shipped binary
  has no saved-source store and cannot start into a populated browse.
- Input is in-process GPUI dispatch; the OS input path and IME are not
  included. A frame is GPUI's own drawn frame, not the compositor's output.
- The startup frame is proven populated, not proven interactive: a row click
  is checked only afterwards, untimed. The "interactive" of R14.2 is only
  partly covered.
- The window is not activated, and a run fails if it is found active when a
  search sample ends or when a child's window facts are read at its end. For
  `startup` that single reading comes after the timed interval. GPUI may hold
  an inactive window's frames to one per 33.3 ms; which pace applied to a
  sample is not recorded.
- The one-per-second pace is counted between first input events, and gaps of
  up to 1,500 ms pass. The owner approved counting from first events
  (2026-12-22).
- The fixture is generated and hash-checked, not committed itself. The owner
  approved that as "version and commit the fixture" (2026-12-22).
- The owner approved the Windows 11 reference host as the reference machine
  for the Windows numbers (2026-12-22). The harness does not judge the
  4-core, 16 GiB and SSD floor and does not record the disk type. R14.4 and
  R14.5 are not measured.
- The `.log` file beside a record is the child's raw stderr and is not
  redacted: read it before sharing it.

## Brand assets

The sidebar shows the project's shield mark, embedded from the docs site's
`static/img/favicon.svg` through `src/assets.rs`, so the site and the app show
one logo. On Windows (MSVC), `build.rs` embeds `brand/vfa.ico` as icon
resource 1, which GPUI loads for the window and the taskbar and Explorer
shows for the executable. Test binaries carry it too, because GPUI loads
resource 1 of the running executable: the `a11y` scenario above checks that
the window's class icon is the application binary's icon. The `screenshots`
scenario checks the sidebar mark in GPUI's own drawn frame. The rendered
taskbar button has not been looked at: the taskbar belongs to another
process. The icon holds the shield mark from 16 to 128 px
and the full badge (`assets/logos/vanguard-frontier-agentic-logo.png`) at
256 px. It is generated, never edited by hand: `tests/brand_icon.rs` fails
when it drifts from either logo. After a logo changes, regenerate it with
`VFA_WRITE_ICON=1` set for that test. Other targets get no executable icon.

## Screenshots

Drawn by the `screenshots` scenario above on Windows 11 at 150% scale, from the
engine's compatibility fixture plus one agent. The checkout path is masked:
the dark boxes with an orange border are redactions, not part of the
application. The 1280x800 views are downscaled from 1920x1200 to 1600x1000;
the narrow view is 960x600. The images are kept once, in `static/img/desktop/`,
so the docs site shows the same files. The evidence of the run that drew them
is under `%TEMP%\vfa-win-shots-<stamp>`, outside the repository.

![Empty start: no checkout selected](../../static/img/desktop/empty-start.png)

![The catalog's Agents with one agent's details](../../static/img/desktop/catalog-agents.png)

![A search text and a provider chosen](../../static/img/desktop/filters-in-use.png)

![A 640x400 window: the list and details stack](../../static/img/desktop/narrow.png)

The filter note under the controls shows only on Providers or with no agents
loaded, so the filtered view shows the search text, the chosen provider and
the enabled Clear filters instead.

To regenerate them, run the command in the `screenshots` scenario above
(`VFA_SCREENSHOT_DIR=static/img/desktop cargo "+$compiler" test --manifest-path
"$manifest" --locked --test native_smoke -- --scenario screenshots --backend
windows --evidence-dir "$evidence_dir"`). The images are captured in process
with GPUI `render_to_image`; nothing reads the screen.

See `provenance/toolkit.json` for exact crate/source identities and facility limits,
and the active task eval under the repository's GPUI spec directory for actual
results. Unexecuted host capabilities remain UNVERIFIED.

## Optional local macOS sandbox

See [the Intel Docker-OSX sandbox](dev/macos/README.md) for an optional local
CLI/build environment. It requires KVM and does not provide ARM64/Metal evidence
or replace any native acceptance gate.
