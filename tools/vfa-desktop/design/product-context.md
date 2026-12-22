# Desktop product and surface context (DRAFT, not approved)

Status: DRAFT for owner approval, prepared for task 6.1 under the owner's
2026-12-20 instruction "Draft for approval". It is not parent-approved. No UI
work may rely on it until the owner approves it, and nothing has been built
from it. Every statement below cites its source in this repository. Anything
the repository does not settle is listed under "Open decisions" rather than
filled in.

Update (2026-12-20): the owner confirmed the product facts below as drafted.
They are now recorded in `tools/vfa-desktop/PRODUCT.md`, written by
`/impeccable init`. The visual constraints, the craft floor and the open
decisions in this document remain a DRAFT awaiting approval.

## Product

- What it is: a native, cross-platform GPUI Kit desktop interface to
  Vanguard Frontier Agentic. It is an additional presentation layer over a
  shared engine, not a port of business rules into widget callbacks and not
  a replacement for the Node.js and Python scripts (requirements.md,
  Introduction).
- What it works on: a local VFA checkout that the operator selects
  explicitly. Catalog browsing is offline. Selection alone grants no trust to
  execute checkout code (requirements.md, Proposed alpha boundary; Glossary,
  "Catalog Checkout").
- Alpha scope: catalog browsing, search and filtering, relationships and
  integrity, workspace coverage, drift and policy views, validation,
  confirmed export, audit and report workflows, and local preferences.
  Placeholder screens do not count (requirements.md, Proposed alpha
  boundary).
- Out of scope for the alpha: web and mobile, auto-update, telemetry,
  extension hosting, a bundled catalog or runtime, and extra CPU
  architectures (requirements.md, Proposed alpha boundary).

## Audience

These are workflows, not authentication roles (requirements.md, User Roles):

- Catalog operator: discovers agents, skills, roles, providers, MCP
  references and rules without reading raw catalog JSON.
- Workspace maintainer: inspects coverage, drift and policy, and previews
  approved changes to a selected local destination.
- Reviewer: examines validation, integrity, operation evidence and reports
  without gaining execution or write permissions.
- Repository maintainer: keeps the existing adapters, scripts and delivery
  working while the native application is added.

## Surfaces

From design.md D4 ("Native desktop presentation"):

| Surface | Content | Interaction contract |
| --- | --- | --- |
| Checkout picker and context bar | Canonical checkout, validity, freshness | Picker or editable path; never auto-trust |
| Catalog | Six collections, shared filters, details | Virtualized list or table, stable row IDs, editable no-match state, unavailable optional fields labeled |
| Relationships and integrity | Edges, missing references and cycles, verified, missing or mismatched assets | Selectable accessible lists and detail panels; no bespoke graph canvas required |
| Workspaces and governance | Registry, coverage, drift, policy findings, input status | Real computed data, per-workspace provenance, explicit partial and not-configured states |
| Validation and jobs | Approved gates, redacted output, cancellation, terminal evidence | Confirmation after trust; keyboard-accessible output; no fake success |
| Export | Selection, platform, destination, plan and conflicts, confirmation | No default-confirm action; stale previews disabled; partial effects visible |
| Audit, reports and preferences | Operation history, report projections, theme and path settings | Confirm file writes; system, light or dark appearance |

Task 6.1 covers only the first row.

## Visual direction: constraints already fixed by the repository

These are requirements, not taste:

- Use standard, release-supported Kit controls, not interactive custom `div`
  widgets. Give each control a stable ID and an explicit accessible name
  (design.md D4).
- Default appearance follows the OS, with a persisted override. Content and
  focus indicators stay readable in light and dark (design.md D4; R13.8).
- Status and error meaning is carried by text, never by color alone (R13.5).
  The data and operation status words are fixed: `LOADING`, `CURRENT`,
  `EMPTY`, `PARTIAL`, `STALE`, `UNAVAILABLE`, `NOT_CONFIGURED`, and `QUEUED`,
  `RUNNING`, `CANCELLING`, then a terminal status (requirements.md,
  Glossary).
- Focus is always visible, with predictable Tab and Shift-Tab order. Dialogs
  scope focus and return it to the control that opened them (R13.2, R13.3).
- At 200% text or UI scale in a 1280×800 logical-pixel window, critical
  controls stay reachable by resizing or scrolling (R13.6).
- Catalog content stays inert: no remote images, no active catalog HTML, no
  automatic links and no embedded WebView. Assets are bundled locally
  (design.md D4).
- Launching and browsing cause no telemetry, downloads, network requests,
  credential prompts or privilege elevation (R15.1, R15.7).

## Craft floor: the minimum any 6.1 UI must meet

Taken from R13.1 to R13.8 and design.md D4:

- Every 6.1 flow works with the keyboard alone and with the pointer alone.
- Every interactive control exposes its name, role, state and action to
  assistive technology.
- Every state the picker can be in has visible text: no checkout selected,
  valid, `UNAVAILABLE` with a corrective action, and locked because an
  operation is not yet terminal (R1.1, R1.3, R1.6).
- Real-window keyboard and platform AT checks are required. Headless tree
  assertions alone do not count (R13.7).

## Open decisions for the owner

The repository does not settle any of these, so this draft leaves them
open:

1. Brand identity: colors, accent, logo or icon. The bootstrap window shows
   only the plain title "Vanguard Frontier Agentic — desktop bootstrap"
   (`tools/vfa-desktop/src/lib.rs`).
2. Typography beyond Kit's defaults.
3. Density: compact (tool-like) or comfortable.
4. Tone of voice for labels, empty states and errors.
5. Layout of the shell: where the context bar sits, and how surfaces are
   navigated (sidebar, tabs or another pattern).
6. Whether Impeccable's craft guidance adds anything to the floor above for
   a native desktop app. `evals.md` notes that its web detector and mobile
   guidance do not validate GPUI desktop.

## Approval

To approve, the owner confirms this document, or amends it, and answers or
defers each open decision. Until then, task 6.1 stays blocked and unchecked.

Owner decisions (2026-12-20). The constraints and craft floor above are
approved as drafted, and the open decisions are answered:

1. Brand: GPUI Kit's default theme plus one restrained accent color; no logo
   or icon yet. The owner did not name the accent. Until they do, the
   accent is Kit's own theme primary color, so no color is invented here.
2. Typography: Kit's default fonts.
3. Density: compact and tool-like. Critical controls must still stay
   reachable at 200% scale (R13.6).
4. Tone: plain and factual. Short, literal text names the state and the next
   action, for example "No checkout selected. Choose a folder to load its
   catalog." No jokes and no marketing voice.
5. Shell layout: a persistent context bar at the top shows the selected
   checkout and its status, and a left sidebar navigates the surfaces. 6.1
   builds the bar, the picker and the sidebar frame; later tasks fill the
   surfaces.
6. Impeccable: advisory review only, on top of the craft floor. Its web
   detector cannot check GPUI, so it is never acceptance evidence.

This approves the visual direction only. It does not check task 6.1, and
6.1's task dependencies still apply.
