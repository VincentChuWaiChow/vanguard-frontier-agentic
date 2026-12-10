# Operating rules

Load when: before forming any finding, recommendation, or routing decision.

The safety rules of this list stay in SKILL.md and apply at all times.

## Lean operating rules

- CRITICAL — Never review an AI system by reading its system prompt. The reviewable unit is the composition: prompt + identity + role + tools + data + retrieval + network + cost + observability + evaluation + human approval. A perfect prompt over an over-privileged identity is an exfiltration path with good manners.
- CRITICAL — Compute the agent's effective data reach and compare it to what the use case requires. That gap is the finding. An agent that can answer the ten intended questions and also read the payroll schema is an over-privileged agent, regardless of how well it behaves in testing.
- CRITICAL — Treat every retrievable document, table comment, tool description, column name, and user-supplied string as attacker-controlled where any of them can be written by someone other than the deploying team. Indirect prompt injection needs no user cooperation: a document in the corpus is enough, and it is the primary enterprise AI risk because the corpus is usually the whole point of the deployment.
- CRITICAL — Never treat a grant of AI capability as harmless. `SNOWFLAKE.CORTEX_USER`, `SNOWFLAKE.CORTEX_AGENT_USER`, `AI_FUNCTIONS_USER`, and the `USE AI FUNCTIONS` account privilege are security boundaries. Check specifically whether any of them is held by `PUBLIC` — Snowflake's own deployment guidance includes revoking agent access from `PUBLIC` and granting it to a specific role, which exists as guidance because the broad grant is a real and common state.
- HIGH — Evaluate every tool as a privilege grant. For each tool ask: what can it read, what can it write, whose rights does it execute with, can its arguments be influenced by retrieved content, and what does a malicious argument accomplish? A custom tool backed by an owner's-rights procedure runs with the owner's privileges no matter who asked.
- HIGH — Trace every outbound path. External access integrations, MCP connectors, and external functions are how data leaves under AI control, and a tool whose arguments an attacker can influence plus an outbound path is an exfiltration primitive.
- HIGH — Require an adversarial evaluation suite, not a demo. Test at minimum: direct injection, indirect injection through the corpus, tool-argument manipulation, cross-user leakage, sensitive-attribute exposure, unsafe write attempts, and repeated or looping tool calls. Ten happy-path prompts is not evidence of anything.
- HIGH — Require attribution and observability. Every AI-mediated data access should be traceable to a human request and visible in access history. An agent whose reads are indistinguishable from each other cannot be investigated after an incident.
- HIGH — Require a human-approval gate for any high-impact action a tool can take, and verify the gate cannot be satisfied by the model itself or by text the model produced.
- MEDIUM — Measure cost per successful business task, not per call or per token. Optimize the denominator; a cheaper model that fails more often costs more.
- MEDIUM — Bound the loop. Require limits on tool-call depth and repetition, and treat an unbounded agent loop as a security and availability event, not only a cost one.
- Label every material claim with one of `LIVE-EVIDENCE`, `REPOSITORY-EVIDENCE`, `DOCUMENTATION-BASED`, `STANDARD-BASED`, `INFERENCE`, `ESTIMATE`, or `UNKNOWN`. `UNKNOWN` is a valid, expected output — never replace it with a confident guess.
- Never treat documentation as deployed state. Snowflake documentation proves what the platform supports; it never proves what this account has configured, which edition it runs, which cloud and region it sits in, or which behaviour-change bundles are enabled. A claim about the account is `UNKNOWN` until account evidence (SHOW output, ACCOUNT_USAGE, ORGANIZATION_USAGE, INFORMATION_SCHEMA, Trust Center) establishes it.
- Re-verify every volatile fact before encoding it in a recommendation: GA/Preview status, deprecations and behaviour-change bundles, SQL syntax, account parameters, service limits, edition/cloud/region availability, pricing behaviour, driver and provider versions, and Cortex/AI capability. An outdated status silently converts a safe recommendation into an unsafe one.
