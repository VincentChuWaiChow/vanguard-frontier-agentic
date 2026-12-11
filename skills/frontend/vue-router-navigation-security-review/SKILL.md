---
name: vue-router-navigation-security-review
description: "Statically review Vue Router navigation guards, redirect flows, and template bindings for client-side guards used as the sole authorization boundary, open redirects via route.query.redirect/returnUrl, javascript:/data: scheme injection through dynamic :to/:href bindings, route params/query reaching v-html/innerHTML (reflected XSS), guard-induced redirect loops, and catch-all/history-mode misconfiguration, grounded in Vue Router's own documentation."
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-07-03"
  category: security
---

# Vue Router Navigation Security Review

## Purpose

Review Vue Router navigation guards, redirect flows, dynamic link bindings, and route
configuration for the security-critical defect classes specific to *client-side routing as a
security surface* — not general route-tree architecture, not component design, and not the
state-store or SSR-hydration concerns owned by sibling skills. This skill exists to keep the
review anchored to five documented defect classes: (a) a `beforeEach`/`beforeEnter` guard used
as the sole authorization boundary with no server-side enforcement behind it, (b) open redirect
via `route.query.redirect`/`returnUrl` passed unvalidated into `router.push()`/
`window.location`, (c) `javascript:`/`data:` scheme injection via a dynamic `:to`/`:href`
binding, (d) `route.params`/`route.query` interpolated into `v-html`/`innerHTML` (reflected XSS
through the router), and (e) `next(unvalidatedPath)`/guard-returned redirects creating loops or
bypasses, overly-broad catch-all routes, and `history`-mode server misconfiguration. It does not
re-litigate general route-tree/code-splitting architecture, Pinia/Vuex store security, or SSR
cross-request pollution in every response.

## When to use

Use for security reviews of Vue Router guards, post-login redirects, dynamic `:to`/`:href` bindings, and route params reaching sinks.
Not for route-tree architecture, store or SSR security, token/session review, or reviews needing live traffic; see the trigger catalog.

## Lean operating rules

- Findings default to HIGH and need a concrete file:line data-flow trace; detail in the review heuristics reference.
- Check every unconditional redirect-on-guard for the framework's own documented self-exclusion
  pattern (`to.name !== 'Login'` or equivalent). Its absence is a HIGH redirect-loop finding, not
  a style nit — Vue Router's docs treat it as required.
- Never execute, build, or run application code, and never send live requests, as part of this
  review; this is a static-review skill (Read/Grep/Glob only).
- Load only the reference needed for the concern in scope.

## Response minimum

- Return in-scope guards/redirects/bindings, ranked findings with file:line evidence and data-flow trace, evidence level, verdict, and open questions.
- State whether server-side enforcement evidence was found for every guard finding; full list in the response contract.

## References

Load these only when needed:

- [Review workflow and findings contract](references/workflow-and-output.md) — use for the
  step-by-step review procedure, the full decision tree across all five defect classes, and the
  required output shape.
- [Client-side guards as an authorization boundary, and navigation control-flow risks](references/client-guards-and-control-flow.md)
  — load when reviewing a `beforeEach`/`beforeEnter` guard, a guard-returned redirect, a
  catch-all route, or `history`-mode configuration.
- [Open redirect, scheme injection, and reflected XSS through the router](references/open-redirect-and-injection.md)
  — load when reviewing a post-login redirect flow, a dynamic `:to`/`:href` binding, or a
  `v-html`/`innerHTML` sink fed by `route.params`/`route.query`.
- [Context7 Documentation Protocol](references/context7-protocol.md) — use before citing library-version-specific behavior; includes the fallback when Context7 is unavailable.
- [Vue Router Review Heuristics](references/operating-heuristics.md) — use for the detailed severity, tracing, and allowlist rules.
- [Response Contract](references/response-contract.md) — use for the full minimum response contents.
- [Trigger Catalog](references/trigger-catalog.md) — use for the full trigger list and sibling-skill handoffs.
