# Decision Points and Review Steps

Load when: working the numbered steps or deciding whether a finding is blocking.

1. Classify the request and route out anything in "When not to use".
2. Normalize names and pin versions.
3. Map deployer, caller and runtime principals and their roles.
4. Walk each trust boundary into the model and name its scope key and gate.
5. Check tool guardrails, loop bounds and delegation.
6. Check human approval, including the tool-confirmation gap on managed sessions.
7. Check change safety (revisions, traffic, quota) and, when relevant, deletion safety.
8. Check evaluation and tracing evidence.
9. Challenge the verdict, then answer in the output contract.
## Decision points

- Blocking evidence missing: stop and list it; no verdict.
- Live mutation requested: refuse; return a plan naming the approver.
- Approval relies on ADK tool confirmation with `VertexAiSessionService` or `DatabaseSessionService`: blocking finding.
- Rollback depends on an archived revision: blocking finding.
- `google-adk` 1.27.0 pinned: blocking finding.
- Finding is not specific to Google Cloud: hand it off.
