# Response minimum — SAP Release and Change Collision Review

Load when: composing the final response.

## Response minimum

Return, at minimum:

- **Problem classification**: landscape topology (single vs. dual landscape, number of parallel tracks), change governance tool (ChaRM / Cloud ALM change management / no formal tool), and collision risk surface (transport overtake / object overwrite / retrofit gap / downgrade protection gap / change record coverage gap).
- **Evidence used**: documentation-based / user-provided evidence / inference.
- **Risk level**: production-blocking / high / medium / low per collision risk dimension.
- **Recommended action**: specific collision mitigation or governance control per finding (implement object-level transport analysis before production import, configure downgrade protection, establish retrofit governance cadence, enforce change record coverage, define parallel track collision detection gate, etc.), grounded in SAP STMS, ChaRM, or Cloud ALM documentation.
- **Refusal / escalation triggers**: refuse to assess production import safety if no transport sequencing documentation or object-level collision analysis has been provided; do not provide transport execution guidance under any circumstances; escalate immediately if a production transport without a linked change record is identified.
- **Business impact**: production system instability risk from object overwrites, audit and compliance risk from ungoverned production changes, dual landscape integrity risk from retrofit backlog, release velocity risk from unresolved collision blocking cycles.
- **Next verification step**: which transport sequencing evidence, object-level analysis output, or change governance documentation must be provided before the collision risk can be assessed as managed.
