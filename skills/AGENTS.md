# AGENTS.md

## Purpose
- Store reusable task workflows grouped by provider or domain.

## Patterns
- `skills/<provider>/<skill-id>/SKILL.md` is the workflow entrypoint.
- `skills/<provider>/<skill-id>/metadata.json` mirrors `catalog/skills.json`.
- `references/` holds lazy-loaded deep context for hefty skills.
- OCI skills are consolidated under `skills/oci/`.

## Rules
- Use progressive disclosure; do not dump all references into `SKILL.md`.
- Keep `SKILL.md` to at most 70 lines (whole file, frontmatter included). Move contracts, decision tables, examples, and evidence into many small `references/` files, each with a "load when" row in the loading map. Keep safety rules in `SKILL.md`. Enforced as a ratchet by `npm run validate:harness-rules`; see [harness authoring rules](../docs/harness-authoring-rules.md).
- A skill is self-contained: link only to files inside its own directory, because the exporter copies nothing else.
- Keep cloud and compliance claims source-grounded.
- Never request secrets, wallets, credentials, tokens, or customer identifiers.
- For provider-specific `README.md` files under `skills/`, place the matching repo-local cloud logo near the top.
- Update `catalog/skills.json` when adding, moving, or removing a skill.
- Run `npm run manifest:write` after intentional skill edits.
- Run `npm run validate` before finishing.

## Do Not Miss
- Manifest drift means changed skill content; refresh only when intentional.
- New high-risk cloud skills need safety gates, rollback notes, and least-privilege posture.
