# Routing rationale

Load when: you need the reasoning behind the routing table, or the context-window rationale for delegating.

The orchestrator's context window is the scarcest resource in a session. Every file dump,
log tail, and grep result read directly is context that can no longer hold the plan, the
spec, or the diff under review. Delegation exists to keep that window for judgment.

Opus 5.5 is the daily driver: it is the orchestrator, and it makes the code edits. Reading
work goes to cheaper models.
Search and log-reading are summarization jobs: a cheaper model reads a lot and returns a
little, and that is exactly the trade you want. Code edits are the opposite. They are where a
subtle mistake costs a CI cycle and a reviewer's trust, and a spec rarely captures every
invariant the surrounding code depends on. Keep them on the model that holds the whole plan.

Docs prose is the judgment call in this table. It is not code, so a Sonnet writer with an
exact file-scoped spec is still the default. Anything that encodes facts (model names,
command flags, API shapes) gets verified by the orchestrator before acceptance, whoever wrote it.
