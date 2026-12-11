# Inputs and Evidence Requirements

Load when: preparing the payload or deciding whether evidence is sufficient.

## Minimum payload (required inputs)
- Sanitized Agentforce  agent
  configuration: agent name, role description, topic assignments, action
  allowlist, grounding configuration.
- Description of the agent's intended scope and business function.
- Human handoff design: conditions under which the agent escalates to a human.
- Audit logging configuration (or note that it is undocumented).
- Environment: sandbox or production (use placeholder).

## Evidence requirements
- Sanitized agent configuration export or detailed description; no credentials,
  session tokens, or customer data.
- Action allowlist (complete list of permitted actions).
- Human handoff conditions.
- Audit logging configuration.
