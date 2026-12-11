---
name: vue-state-store-security-review
description: Statically review Pinia and legacy Vuex state stores for sensitive data persisted to localStorage/sessionStorage without scoping, untrusted server-payload hydration (window.__pinia/__INITIAL_STATE__) with un-escaped state serialization, SSR store-singleton cross-request pollution, store plugins/$subscribe/$onAction acting on untrusted payloads, client-held role flags used as an authorization source of truth, and devtools state exposure in production builds.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-07-03"
  category: security
---

# Vue State Store Security Review

## Purpose

Review Pinia and legacy Vuex state-store code for the security-critical defect classes that
are specific to *state stores* as a component — not general Vue architecture, not composable
design, and not SSR hydration/injection issues that belong to `vue-ssr-security-review`. This
skill exists to keep the review anchored to five documented defect classes: (a) sensitive data
persisted client-side without scoping, (b) store hydration from an untrusted server payload
with un-escaped serialization, (c) SSR store-singleton cross-request pollution, (d) store
plugins/hooks acting on untrusted payloads and client-held flags used as an authorization
source of truth, and (e) devtools state exposure in production. It does not re-litigate
general reactivity/composable architecture, v-html/URL-injection review (covered by
`vue-ssr-security-review`), or Composition API design quality (covered by
`vue-composition-api-architecture-review`) in every response.

## When to use

Use for security reviews of Pinia or Vuex state stores: persistence, SSR `createPinia()` cross-request pollution and hydration, store plugins, and client-held `isAdmin`-style flags.
Not for v-html review, composable architecture, library choice, or reviews needing live traffic; see the trigger catalog.

## Lean operating rules

- Findings default to HIGH and need a concrete file:line data-flow trace; `persist: true` without `pick` persists the entire state.
- Hydration: `pinia.state.value = JSON.parse(window.__pinia)` needs escaped serialization — `devalue` over naive `JSON.stringify`.
- Detail lives in the review heuristics reference.
- Never execute, build, or run application code, and never send live requests, as part of this
  review; this is a static-review skill (Read/Grep/Glob only).
- Load only the reference needed for the concern in scope.

## Response minimum

- Return in-scope stores/plugins, ranked findings with file:line evidence and data-flow trace, evidence level, verdict, and open questions.
- State which persisted fields `pick`/`paths` cover and whether a server-side re-check was found; full list in the response contract.

## References

Load these only when needed:

- [Review workflow and findings contract](references/workflow-and-output.md) — use for the
  step-by-step review procedure, the decision tree across all five defect classes, and the
  required output shape.
- [Client-side persistence and hydration](references/persistence-and-hydration.md) — load when
  reviewing `pinia-plugin-persistedstate`/`vuex-persistedstate` configuration, SSR store
  creation/singleton risk, or server-payload hydration (`window.__pinia`/`__INITIAL_STATE__`).
- [Untrusted payloads and authorization](references/untrusted-payloads-and-authorization.md) —
  load when reviewing `$subscribe`/`$onAction`/Vuex-plugin hooks, client-held role/permission
  flags used for access control, or devtools production exposure.
- [Acceptance rubric](references/acceptance-rubric.md) — the enumerated defect/false-positive
  list this skill's rules were authored against; load if you need the underlying catch list
  rather than the operating rules derived from it.
- [Context7 Documentation Protocol](references/context7-protocol.md) — use before citing library-version-specific behavior; includes the fallback when Context7 is unavailable.
- [Vue State Store Review Heuristics](references/operating-heuristics.md) — use for the detailed severity, tracing, and false-positive rules.
- [Response Contract](references/response-contract.md) — use for the full minimum response contents.
- [Trigger Catalog](references/trigger-catalog.md) — use for the full trigger list and sibling-skill handoffs.
