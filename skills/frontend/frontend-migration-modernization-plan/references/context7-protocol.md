# Context7 Documentation Protocol

Load when: making version-sensitive library or API claims, or when Context7 is unavailable.

Every framework-specific migration API, codemod name, config flag, or "recommended path" claim in a response must be traceable to one of:

1. **Context7-verified** — resolved via `mcp__Context7__resolve-library-id` then confirmed with `mcp__Context7__query-docs` against the specific library (e.g. `/reactjs/react.dev`, `/vercel/next.js`) in this session or a prior verification you can cite by source URL.
2. **Official docs (direct citation)** — a specific docs URL, used when Context7 has no coverage for that library/version.
3. **Inference** — explicitly labeled as such; never presented as a verified codemod/flag.

Do not invent codemod names, CLI flags, or config keys. If Context7 and official docs both lack coverage for a specific claim (e.g. an exact flag for a niche bundler), say so and mark it `inference — verify against installed tooling` rather than guessing. Re-verify before citing if the last check is not from the current session, since migration tooling and recommended paths change across releases (e.g. Next.js has shipped multiple generations of App Router migration guidance; React Compiler adoption guidance is still evolving).

Confirmed in this skill's authoring session (re-verify if stale):

- Next.js ships `npx @next/codemod cra-to-next` for CRA → Next.js migration, and a `rewrites().fallback` config for proxying unmigrated routes during incremental strangler cutover. Source: `vercel/next.js` docs (`01-app/02-guides/upgrading/codemods.mdx`, `01-app/03-api-reference/05-config/01-next-config-js/rewrites.mdx`).
- Next.js explicitly supports `app/` and `pages/` directories coexisting during App Router migration and recommends breaking the migration into small incremental steps. Source: `vercel/next.js` docs (`01-app/02-guides/migrating/app-router-migration.mdx`).
- React Compiler supports incremental adoption via `compilationMode: 'annotation'` plus `"use memo"` / `"use no memo"` directives, letting teams opt components in/out individually before flipping to full inference mode. Source: `reactjs/react.dev` docs (`reference/react-compiler/directives.md`, `learn/react-compiler/incremental-adoption.md`).
