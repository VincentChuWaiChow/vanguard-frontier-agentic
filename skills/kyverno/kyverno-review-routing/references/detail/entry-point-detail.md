# Entry-point detail

Load when: the SKILL.md summary lines are not enough and the full triggers, inputs, rules, procedure steps or response contract are needed.

## Triggers (full text)

- A board finding must become a Jira issue or Confluence page with a stable decision ID.

## Optional inputs (full text)

- Kyverno controller, CLI and Kubernetes versions; served API group/version/kind; policy revision.
- Existing Jira keys or Confluence page identifiers with their current revision, when an update rather than a draft is wanted.

## Operating rules (full text)

- No agent approves its own conclusion; no majority vote; a reviewer who names the missing evidence outranks repetition of an assumption.
- Explicit live change requests become an approval-bound handoff to `kubernetes-live-admission-policy-guard-agent`; never auto-dispatch it.

## Decision procedure (full text)

1. Split the request into decisions; give each a local ID (`KYV-DEC-NNNN`) and frame it in business terms.
2. Record request kind: advisory review, runtime evidence collection, or explicit execution.
3. Pick one lead per decision from the [routing table](../routing-table.md); record the lead's provisional conclusion and the easiest way it could be wrong.
4. Add referrals only where an independent answer could change the result; each carries the decision ID, scoped evidence IDs and one return question.
5. Assign an independent challenger for promotion to enforcement, broad exceptions, trust-root changes, destructive lifecycle changes and fleet upgrades ([referral and challenge](../referral-and-challenge.md)).
6. Resolve disputes by matching evidence type to claim, never by count of agreeing agents; record conflicting observations, missing discriminator and human owner.
7. Return one outcome per decision (`supported`, `conditional`, `blocked`, `indeterminate`) mapped to the repository verdict, with exposure, exact scope, counterexample, suggested action, rollback limits and evidence owner.
8. Validate the record with `scripts/validate_board_decision.py` against [the decision schema](../../assets/board-decision.schema.json) when a structured record is produced.
9. Draft Jira and Confluence artifacts through the existing skills with the same decision ID ([Atlassian handoff](../atlassian-handoff.md)); for live changes follow [live handoff](../live-handoff.md).

## Response minimum (full text)

- Ordered routing: decision ID, lead, referrals (with return questions), challenger where required.
- Per decision: board outcome and repository verdict, exact scope, evidence types used and what they omit, business exposure, counterexample, suggested action (separate from authority), rollback limits, evidence owner.
- Recorded dissent with its missing discriminator and human owner; unknowns with the smallest settling item.
- Next owner, and any Jira or Confluence draft carrying the decision ID (local ID until a real key or page exists).
