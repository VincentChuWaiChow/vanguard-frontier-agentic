# Response minimum — SAP Guarded Role Assignment

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: role change type (assign/revoke), role type, target system, and environment tier.
- **Evidence used**: live evidence (with command log) / documentation-based / user-provided / inference.
- **Risk level**: always risk-critical for non-development targets; critical for any financial, payroll, or system-administration role.
- **Recommended action**: current step in the 17-step sequence and what is needed to advance.
- **Refusal / escalation triggers**: refuse if approval gate not cleared; refuse if SoD violation detected (step 9 or step 12); refuse if self-approval attempted; refuse if any step is missing; refuse if rollback plan is absent; refuse if broad admin role requested.
- **Business impact**: what access changes if the assignment succeeds; what business processes are affected if the revocation is unintended.
- **Next verification step**: which step number is next and what evidence is required.
