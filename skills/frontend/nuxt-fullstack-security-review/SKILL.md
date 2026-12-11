---
name: nuxt-fullstack-security-review
description: Statically review Nuxt 3/4 full-stack code for private secrets exposed via runtimeConfig.public/NUXT_PUBLIC_* env vars, useState/module-scope cross-request state pollution in Nitro, server-route SSRF via $fetch/ofetch with blind useRequestHeaders/credential forwarding, NuxtPayload/useState serialization reaching an XSS sink, and missing security response headers (routeRules headers, nuxt-security), grounded in Nuxt's own documentation via Context7.
allowed-tools: Read Grep Glob
metadata:
  author: "github: VincentChuWaiChow"
  version: "0.1.0"
  updated: "2026-07-03"
  category: security
---

# Nuxt Fullstack Security Review

## Purpose

Review Nuxt 3/4 full-stack code — `nuxt.config.ts`, `composables/`, `plugins/`,
`server/api/`, `server/routes/`, `server/middleware/`, and templates using
`useState`/`v-html` — for five defect classes Nuxt's own documentation and its
long-lived Nitro server model make security-critical: (a) private secrets placed
under `runtimeConfig.public` (or fed by `NUXT_PUBLIC_*` env vars) so they ship in the
client bundle, (b) `useState`/module-scope reactive or mutable state leaking across
requests in Nitro's single long-lived process, (c) server-route SSRF via
`$fetch`/`ofetch` to a user-controlled URL and blind forwarding of
`useRequestHeaders()`/credentials, (d) `NuxtPayload`/`useState` data reaching an
unsanitized render sink (XSS), and (e) missing security response headers
(`routeRules` `headers`, the `nuxt-security` module, `useResponseHeader`). This
skill exists so the review stays anchored to these five documented, structural
defect classes instead of drifting into a general "Nuxt code review."

## When to use

Use for Nuxt 3/4 full-stack security reviews: runtimeConfig/routeRules, server routes, useState/payload rendering, pre-launch review.
Not for client-only Nuxt architecture, non-Nuxt Vue SSR, store/router-only security, or reviews needing live traffic; see the trigger catalog.

## Lean operating rules

- Findings in the five defect classes default to HIGH and need a concrete file:line data-flow trace; detail in the review heuristics reference.
- Never execute, build, or run application code, and never send live requests, as
  part of this review; this is a static-review skill (Read/Grep/Glob only).
- Load only the reference needed for the concern in scope.

## Response minimum

- Return in-scope files, ranked findings with file:line evidence and data-flow trace, evidence level, verdict, and open questions.
- State whether a sanitizer is on every traced render-sink path; full list in the response contract.

## References

Load these only when needed:

- [Review workflow and findings contract](references/workflow-and-output.md) — use
  for the step-by-step review procedure, the full decision tree across all five
  defect classes, and the required output shape.
- [runtimeConfig exposure and cross-request state pollution](references/runtime-config-and-cross-request-state.md)
  — load when reviewing `nuxt.config.ts`'s `runtimeConfig` block, `NUXT_PUBLIC_*`
  env vars, or `useState`/module-scope reactive/mutable declarations reachable
  from server-rendered code.
- [Server-route SSRF, header forwarding, payload XSS, and missing response headers](references/ssrf-payload-and-response-headers.md)
  — load when reviewing a `server/api`/`server/routes` handler's outbound
  `$fetch`/`ofetch`/`event.$fetch`/`useRequestFetch` calls, a `useState`/payload
  value that renders somewhere, or `routeRules`/security-module configuration.
- [Acceptance rubric](references/acceptance-rubric.md) — the authoritative list of
  defects this skill must catch and the false positives it must not raise; consult
  when unsure whether a pattern is in scope.
- [Context7 Documentation Protocol](references/context7-protocol.md) — use before citing library-version-specific behavior; includes the fallback when Context7 is unavailable.
- [Nuxt Review Heuristics](references/operating-heuristics.md) — use for the detailed severity, tracing, and classification rules.
- [Response Contract](references/response-contract.md) — use for the full minimum response contents.
- [Trigger Catalog](references/trigger-catalog.md) — use for the remaining triggers and the sibling-skill handoffs.
