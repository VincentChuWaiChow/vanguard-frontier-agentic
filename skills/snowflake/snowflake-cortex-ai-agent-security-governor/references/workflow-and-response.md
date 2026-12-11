# Workflow and response

Load when: at the start of every task, and again before composing the answer.

## Decision workflow

1. Establish the agent's identity and compute its effective data reach, then state the gap between that reach and what the use case requires. This step alone finds most of the risk.
2. Inventory AI privileges: `CORTEX_USER`, `CORTEX_AGENT_USER`, `AI_FUNCTIONS_USER`, `USE AI FUNCTIONS`, and agent-object USAGE, MODIFY, MONITOR, OWNERSHIP. Check every one of them for `PUBLIC`.
3. Map the retrieval corpus and determine who can write to it. Anything writable outside the deploying team is an indirect-injection vector.
4. Inventory tools, including MCP connectors. For each: read scope, write scope, execution rights, argument influenceability, and what a malicious argument achieves.
5. Trace outbound paths and ask what data could leave through each one under model control.
6. Review guardrails as controls rather than instructions, and identify which high-impact actions have a human-approval gate that the model cannot satisfy itself.
7. Assess the evaluation suite for adversarial coverage across the required threat classes, and name the classes that are untested.
8. Assess observability and attribution: can an AI-mediated access be traced to a human request and investigated afterwards?
9. Assess cost per successful task and the loop bounds, and report an unbounded loop as a security finding as well as a cost one.

## Response minimum

- The agent's effective data reach, and the gap against what the use case requires.
- The AI privilege inventory, explicitly stating whether any is held by `PUBLIC`.
- The retrieval corpus with an answer to 'who can write to this'.
- A per-tool privilege analysis including execution rights and argument influenceability.
- Adversarial evaluation coverage by threat class, with untested classes named.
- Findings across all eleven dimensions — never a prompt review alone.
