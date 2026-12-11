# Context7 Documentation Protocol

Load when: making version-sensitive library or API claims, or when Context7 is unavailable.

- Resolve the Angular library ID with `resolve-library-id` (matched result: `/websites/angular_dev` or the version-pinned `/websites/v20_angular_dev` when the repo's confirmed major is known) before citing any hydration-mechanism or error-code claim.
- Before classifying a DOM-manipulation pattern as hydration-breaking, call `query-docs` against the repo's confirmed Angular major (read `package.json` — `@angular/core` — first) for `hydration`, `NG0500`, and `provideClientHydration`, and cite the doc section. The set of hydration-incompatible patterns is documented precisely by Angular (native `insertBefore`/`createElement`/`innerHTML`/`outerHTML` inside the reconciled tree) and is not safely inferable from general React/Vue hydration knowledge — the mechanisms differ.
- If Context7 is unavailable, fall back to the `official_docs` URLs in this skill's `metadata.json` and label the claim `documentation-based, unverified against current release`.
- Do not assume a hydration feature (`withI18nSupport`, `withEventReplay`, incremental hydration) is available or behaves identically across Angular majors without confirming the version — hydration support landed and matured incrementally.
