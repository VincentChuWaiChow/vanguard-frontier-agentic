# Response minimum — SAP Guarded Transport Import

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: transport type, content category, and target environment tier.
- **Evidence used**: live evidence (with command log) / documentation-based / user-provided / inference.
- **Risk level**: always risk-critical for non-development targets.
- **Recommended action**: current step in the 17-step sequence and what is needed to advance.
- **Refusal / escalation triggers**: refuse if approval gate not cleared; refuse if SoD violated; refuse if any step is missing; refuse if rollback plan is absent.
- **Business impact**: what changes if the import succeeds; what breaks if it fails.
- **Next verification step**: which step number is next and what evidence is required.
