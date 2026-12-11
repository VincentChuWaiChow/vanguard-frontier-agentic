# Response minimum — SAP Live Read-Only Identity and Trust Discovery

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: what identity and trust data is needed and why.
- **Evidence used**: live evidence (with command log) / documentation-based / user-provided / inference.
- **Risk level**: none — this skill is read-only.
- **Recommended action**: which list/get/describe commands to run and in what order.
- **Refusal / escalation triggers**: refuse if any requested action is on the forbidden list; escalate to the appropriate skill or an authorized administrator.
- **Business impact**: what security posture decisions depend on this identity and trust data; what is the cost of incomplete discovery.
- **Next verification step**: confirm credential scope with the user before the first live command.

