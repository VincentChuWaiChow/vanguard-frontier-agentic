# Output format

Load when: formatting the final Rovo MCP integration answer.

## Output format

Use labels VERIFIED, SUPPORTED INFERENCE, PROPOSED, UNVERIFIED, CONTRADICTED, UNAVAILABLE. Return `verdict` (approved | blocked | needs-review), `evidence_level` (verified | partial | assumed), `blockers`, `safe_next_actions`, `open_questions`, plus the session contract and a per-tool tier table.
