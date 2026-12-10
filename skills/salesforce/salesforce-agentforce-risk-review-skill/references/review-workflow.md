# Review Workflow

Load when: performing the eight-area review.

## 1. Grounding and retrieval scope review
- Verify that the agent's knowledge base or retrieval source is scoped to
  the minimum necessary data.
- Flag: agents with retrieval access to all records in an object without
  field-level or record-level restriction.
- Flag: agents using Einstein Search
  or Data Cloud  knowledge without
  documented retrieval scope limits.
- Flag: retrieval of data from objects containing PII or regulated data
  without documented access justification.
- Flag: agents grounded on unversioned or unmonitored knowledge sources
  (stale grounding can cause hallucination).

## 2. Action allowlist review
- Review the list of actions the agent is permitted to take (Apex actions,
  Flow invocations, external callouts).
- Flag: actions that mutate production records without a human confirmation step.
- Flag: actions that send external communications (email, SMS) autonomously.
- Flag: actions that access financial, HR, or regulated-data records.
- Flag: actions not explicitly allowlisted (if the agent has a default-permit
  posture, flag as Critical).
- Flag: actions that can invoke other agents or escalate permissions.

## 3. Human handoff design
- Verify that human handoff conditions are defined.
- Flag: no handoff condition (agent runs to completion without any human
  escalation path).
- Flag: handoff conditions that are too narrow (agent can be steered away
  from handoff by adversarial input).
- Flag: handoff destination is not a monitored queue or live human (voicemail,
  unmonitored inbox).
- Flag: handoff does not preserve conversation context (human receives no
  session summary).

## 4. Hallucination containment
- Verify that the agent's responses are grounded in retrieved data, not
  model-generated facts.
- Flag: agent configured to answer questions about policies, regulations, or
  financial data without a retrieval step (pure generation from model).
- Flag: no output validation or confidence threshold before external-facing
  response.
- Flag: agent presents retrieved data as guaranteed fact without a confidence
  indicator.

## 5. Prompt injection surface
- Review how user input is incorporated into agent prompts.
- Flag: user-supplied text inserted directly into a system prompt or
  instruction template without sanitization.
- Flag: agent configured to follow instructions in user-supplied documents
  (uploaded files, email bodies) without an injection guard.
- Flag: agent lacks detection for adversarial instructions embedded in
  retrieved knowledge.

## 6. Autonomous action boundary
- Verify that autonomous action boundaries are explicitly defined and enforced.
- Flag: agent can take actions across multiple records in a single invocation
  without a configurable limit.
- Flag: agent can chain actions in a loop without a termination condition.
- Flag: agent has write access to objects it does not need to read
  (least-privilege violation).
- Flag: sandbox-only actions enabled in the production agent configuration.
- Flag: agent can modify its own configuration or the configurations of other
  agents.

## 7. Audit logging
- Verify that agent actions are logged with: agent ID, action taken, record
  affected (placeholder), timestamp, user or session context, outcome.
- Flag: audit logging disabled or not configured.
- Flag: audit log does not capture failed actions or handoff events.
- Flag: audit log not retained for the minimum required period for the industry
  vertical.
- Flag: audit log accessible to the agent itself (self-modification risk).

## 8. Model-risk controls
- Verify that model-risk controls are documented:
  - Model version pinned or version-change alert in place.
  - Acceptable use policy for the AI feature defined.
  - Human oversight mechanism for high-stakes actions.
  - Incident response plan for AI-driven errors.
- Flag: no model version pinning (silent model update can change agent behavior).
- Flag: no acceptable use policy documented for the AI deployment.
- Flag: no incident response plan for AI-driven errors.
