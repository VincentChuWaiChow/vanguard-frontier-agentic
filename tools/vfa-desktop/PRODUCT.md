# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Confirmed by the owner (2026-12-20) from the Desktop requirements
(`.kiro/specs/gpui-desktop/requirements.md`, User Roles). These are
workflows, not authentication roles. The app runs with the local user's
filesystem permissions and never elevates privileges.

- Catalog operator: discovers agents, skills, roles, providers, MCP
  references and rules without reading raw catalog JSON.
- Workspace maintainer: inspects coverage, drift and policy, and previews
  approved changes to a selected local destination.
- Reviewer: examines validation, integrity, operation evidence and reports
  without gaining execution or write permissions.
- Repository maintainer: keeps the existing adapters, scripts and delivery
  working while the native application is added.

## Product Purpose

A native, cross-platform desktop interface to Vanguard Frontier Agentic, a
curated marketplace for cloud, zero-trust and compliance-aware AI workflows.
It is an additional presentation layer over a shared engine. It does not
port business rules into widget callbacks, and it does not replace the
terminal UI, the headless commands or the Node.js and Python scripts.
Success for the alpha means real, populated views for every alpha capability;
placeholder screens do not count.

## Positioning

The Desktop shows exactly what the shared engine knows, no more. One engine
serves the terminal, headless and desktop interfaces, so the Desktop's
statuses, previews and terminal outcomes are the same ones the other
interfaces report. Selecting a catalog checkout grants no trust to run its
code, and a successful empty result is never confused with a failed load.

## Operating Context

- Works on a local VFA checkout that the operator selects explicitly,
  independently of the launch directory. Catalog browsing is offline.
- Script execution (gates, export) needs trusted checkout content and local
  helper runtimes. The Desktop never downloads, clones or installs anything.
- Managed workspaces are separately registered destination repositories,
  never implicitly the selected checkout.
- Required native targets for acceptance: Linux x86_64 (Ubuntu 24.04, X11
  and Wayland), macOS on Apple silicon (15+) and Windows x64 (10+). Windows
  11 is the current primary development host. Native macOS verification is
  deferred.

## Capabilities and Constraints

- Native app, not a web page: built with GPUI and GPUI Kit (pinned in
  `tools/vfa-desktop/Cargo.toml`), with no HTML, CSS or embedded WebView.
  `web` is recorded above only because Impeccable has no native-desktop
  value; it means desktop pointer and keyboard conventions, not iOS or
  Android guidance. Impeccable's web detector, live mode and edit hook do
  not apply to this app.
- Alpha scope: catalog browsing, search and filtering, relationships and
  integrity, workspace coverage, drift and policy views, validation,
  confirmed export, audit and report workflows, and local preferences.
- Out of scope for the alpha: web and mobile, auto-update, telemetry,
  extension hosting, a bundled catalog or runtime, and extra CPU
  architectures.
- Fixed vocabulary. Data status: `LOADING`, `CURRENT`, `EMPTY`, `PARTIAL`,
  `STALE`, `UNAVAILABLE`, `NOT_CONFIGURED`. Operation status: `QUEUED`,
  `RUNNING`, `CANCELLING`, then one terminal status of `SUCCEEDED`, `FAILED`,
  `CANCELLED`, `TIMED_OUT` or `INTERRUPTED`.
- Launching and browsing cause no telemetry, downloads, network requests,
  credential prompts or privilege elevation. Catalog content is inert: no
  remote images, active catalog HTML or automatic links.
- A write happens only after the operator confirms one current preview.
  Partial effects stay visible.

## Brand Commitments

- Product name: Vanguard Frontier Agentic.
- No logo, palette, typography or voice guide exists for the Desktop. These
  are undecided; see `tools/vfa-desktop/design/product-context.md`, "Open
  decisions".

## Evidence on Hand

- Real catalog data: the repository's own `catalog/` indexes, and the
  read-only test fixtures in `tools/vfa-engine/tests/fixtures`.
- No testimonials, metrics, screenshots or marketing copy exist. None may
  be invented.

## Product Principles

1. Explicit source, no implied trust: the operator always knows which
   checkout is loaded, and selecting it never authorizes running its code.
2. Honest state: no fake success, no placeholder screens, and `EMPTY` never
   stands in for a failed or stale load.
3. One engine, many presentations: the Desktop adds presentation, never its
   own business rules.
4. Local and quiet: offline browsing, no telemetry, no implicit network or
   writes.
5. Confirm before effect: every write follows an explicit confirmation of
   one current preview.

## Accessibility & Inclusion

From requirements R13.1 to R13.8:

- Every flow, from checkout selection through export confirmation, works
  with the keyboard alone, with a visible focus indicator and predictable
  Tab and Shift-Tab order.
- Dialogs scope focus while open and return it to the control that opened
  them.
- Every interactive control exposes its name, role, value or state, and
  action to assistive technology.
- Status and error meaning is carried by text, never by color alone.
- At 200% text or UI scale in a 1280×800 window, critical controls stay
  reachable by resizing or scrolling.
- Content and focus stay readable in system light and dark appearance and
  in an operator override.
- Acceptance needs real-window keyboard and platform assistive-technology
  checks, not only headless tree assertions.
