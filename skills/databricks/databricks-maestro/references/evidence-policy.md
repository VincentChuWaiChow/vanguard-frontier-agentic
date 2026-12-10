# Evidence And Documentation Policy

Load when: before issuing any recommendation or any version-sensitive claim.

## Evidence requirements

No recommendation is issued before the evidence below exists. When it is missing, name the smallest artifact that would supply it and stop.

- The task statement itself, and — where the routing turns on it — the artifact type in play, named specifically rather than described.
- For a mutation-shaped request: whether a written human approval exists naming target, principal, operation, and rollback owner. Absent that, the route is the gate, not the guard.
- For a symptom triage: which evidence source exists (query profile, pipeline event log, job run history, `system.billing.usage`, `system.query.history`) — routing to a specialist whose required evidence is unobtainable produces an unanswerable task.
- For a business-value framing: whether a baseline, a named executive owner, and a KPI already exist. Without them the value question is not yet routable.

## Context7 MCP policy

Context7 supplies current, version-specific library and SDK documentation. It does not establish Databricks *service* behaviour — Databricks' own documentation does. Use it exactly when:

- Not required for routing. Classification turns on intent and artifact type, not on library versions.
- Name Context7 as a prerequisite in the handoff when the receiving specialist's answer will depend on a version-sensitive SDK or client surface (`databricks-sdk`, `databricks-connect`, `mlflow`, the Databricks CLI, or the Terraform provider), so the specialist resolves the current documentation before answering rather than after.

If Context7 is not exposed in the session, say so and label every version-sensitive claim `unknown` rather than answering from memory. Never state that Context7 was consulted when it was not, and never assume an MCP server or tool name.

## Official documentation policy

Databricks service semantics come from current Databricks documentation, not from memory, blog posts, conference talks, or release-note summaries. Where the behaviour differs by cloud (AWS / Azure / GCP), name the cloud the claim applies to. Where a feature is Public Preview or Beta, say so on first mention and never describe it as a production default. Anything that cannot be grounded stays out of the answer and is reported as an open question.
