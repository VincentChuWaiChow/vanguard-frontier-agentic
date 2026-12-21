# Packet 04: Context7 and primary checks

## Objective

Ground version-sensitive claims in library docs and official pages before they are encoded.

## Ownership (read-only)

Sonnet read-only agent, with a Haiku agent for the std documentation fetch. No file edits.

## Do

- Fetch the std `DefaultHasher` and `HashMap` documentation pages. Report the exact
  statements on stability across releases and on iteration order.
- Query Context7 for any library call signature the new text relies on.
- Check which sources are on the `tests/validate-skill-references.py` allowlist.
- Treat absence from a Context7 result as uncorroborated, not disproven.

## Do not

- Do not widen the allowlist.
- Do not cite sources that are off the allowlist as evidence. Mark them research leads.
- Do not edit.

## Expected output

Quoted statements with URLs and retrieval date, and a list of leads that stay out.

## Handoff format

Summary, evidence, decisions, risks, checks run, open questions.
